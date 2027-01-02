use crate::ball_of_fire;
use crate::bat::fireball;
use crate::body::{Body, Traveller, advance};
use crate::bomb_pictures::{self, Picture};
use crate::dice::Dice;
use crate::enemy::{Enemy, MOST_EXTRA_LEAP};
use crate::geometry::{CELL_SIZE, Cell, Position, Size, Velocity};
use crate::igor::Igor;
use crate::keys::Direction;
use crate::options::Options;
use crate::particle::{Splinters, scatter};
use crate::saw;
use crate::spear::Spear;
use crate::stage::{Birth, Stage};
use crate::{elevator, portal, tuberculoz};

pub const BLAST_RADIUS: f64 = 60.0;
const BOUNCE: f64 = 0.5;
const BOUNCE_ON_WALLS_AFTER_A_BUMPER: f64 = 0.7;
const LOWEST_BOUNCE: f64 = 2.0;
const FUSE_AFTER_A_SAW: f64 = 19.2;
const KICK: Velocity = Velocity { x: 3.5, y: -7.4 };
const RUN_UP_WITH_UNSTABLE_EXPLOSIVES: f64 = 2.5;
const UPWARD_KICK: f64 = 18.0;
const LEAST_DRIFT: f64 = 1.5;
const SMALL_DRIFT: f64 = 0.5;
const CYCLES_BETWEEN_KICKS: f64 = 2.0;
/// Across and up: pears throw their bombs at 45 degrees.
const THROW: f64 = 10.0 * std::f64::consts::FRAC_1_SQRT_2;
const SIGHT_OF_A_MINE: f64 = 50.0;
const LEAP_OF_A_MINE: f64 = 7.0;
const FUSE_OF_A_MINE_THAT_SEES_IGOR: f64 = 35.2;
const FUSE_OF_A_KICKED_MINE: f64 = 22.4;
const EXTRA_SPEED_OF_KICKED_ENEMY_BOMBS: f64 = 3.0;
const EXTRA_FUSE_OF_KICKED_ENEMY_BOMBS: f64 = 16.0;
const REACH_OF_A_LIFT: f64 = 40.0;
const LIFT: f64 = 32.0;
const SPEED_THAT_SHAKES: f64 = 35.0;
/// Of the strength of a blast, for an Igor whose own bombs are unstable.
const SHARE_THAT_THROWS_IGOR: f64 = 0.7;
const KNOCK_AT_THE_EDGE_OF_A_BLAST: f64 = 32.0;
const EXTRA_KNOCK_AT_ITS_CENTER: f64 = 64.0;
const LARGER_REACH_OF_THE_ENEMIES: f64 = 1.4;
const EVEN_LARGER_REACH_OF_A_MINE: f64 = 1.3;
const LIFT_SHAKING: (f64, f64) = (10.0, 3.0);
/// One size per cycle since the bomb was dropped, the last one until the end: measured in the real game.
const SIZES_OF_A_CLASSIC_BOMB: [(f64, f64); 14] = [
    (6.6, 9.55),
    (10.35, 13.6),
    (14.35, 19.75),
    (17.5, 24.9),
    (19.75, 30.85),
    (21.1, 35.4),
    (23.5, 38.65),
    (25.25, 40.6),
    (27.05, 41.8),
    (28.9, 42.2),
    (27.05, 39.5),
    (25.25, 36.1),
    (23.65, 34.05),
    (23.35, 33.8),
];
/// In degrees, for a bomb that has flown.
const SHARPEST_LEAN: f64 = 30.0;
const PROMPTNESS_TO_LEAN: f64 = 0.02;
/// Of a bomb that has landed before it leant as much as the measured one.
const ERROR_ON_ITS_SIZE: f64 = 1.5;
const CYCLES_PER_PICTURE: f64 = 0.8;
/// In degrees.
const SAME_LEAN: f64 = 0.1;
const PICTURES_PLAYED_AGAIN: usize = 15;
/// Of the bombs of the enemies.
const SIZES_OF_ANOTHER_BOMB: (Size, Size) =
    (Size { width: 19.0, height: 21.0 }, Size { width: 66.0, height: 55.0 });
const MOST_CYCLES_IN_A_FRAME: f64 = 1.0;

/// Igor has classic bombs when he enters a level. The coloured rays give him other ones.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum BombKind {
    /// Freezes enemies.
    #[default]
    Classic,
    /// Kills enemies.
    Black,
    /// Knocks enemies and drops them through their platform.
    Blue,
    /// Freezes enemies, as soon as it touches one of them or lands after a kick.
    Green,
    /// Freezes enemies and throws them upwards, with Igor.
    Red,
}

/// Whose bomb it is decides whom it hurts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Explosive {
    OfIgor(BombKind),
    OfAPear,
    /// Left by a kiwi, it waits for Igor.
    Mine,
    /// An orange comes out of it.
    OfTuberculoz,
}

/// Nobody has measured the picture of each bomb at each moment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Contact {
    Certain,
    Possible,
    Impossible,
}

impl BombKind {
    pub const ALL: [BombKind; 5] =
        [BombKind::Classic, BombKind::Black, BombKind::Blue, BombKind::Green, BombKind::Red];

    fn fuse(self) -> f64 {
        match self {
            BombKind::Classic | BombKind::Blue => 45.0,
            BombKind::Black => 100.0,
            BombKind::Red => 38.0,
            BombKind::Green => 200.0,
        }
    }

    /// How long the picture of the blast stays: measured in the real game.
    fn cycles_of_the_blast(self) -> f64 {
        match self {
            BombKind::Classic | BombKind::Green => 16.5,
            BombKind::Black | BombKind::Red => 18.8,
            BombKind::Blue => 30.8,
        }
    }

    fn power(self) -> f64 {
        match self {
            BombKind::Classic | BombKind::Red => 30.0,
            BombKind::Black | BombKind::Blue => 20.0,
            BombKind::Green => 25.0,
        }
    }

    /// For how many cycles, and how strongly, the blast shakes the screen.
    fn shaking(self) -> Option<(f64, f64)> {
        match self {
            BombKind::Classic => Some((11.2, 1.5)),
            BombKind::Black => Some((10.0, 4.0)),
            BombKind::Blue | BombKind::Green | BombKind::Red => None,
        }
    }

    /// A black bomb throws everybody upwards, even those that nothing moves.
    pub fn roll_for_the_leap_of_someone_who_stays(self, dice: &mut Dice) {
        if self == BombKind::Black {
            let _leap = dice.roll(MOST_EXTRA_LEAP);
        }
    }

    fn scatters_ice(self) -> bool {
        matches!(self, BombKind::Classic | BombKind::Green | BombKind::Red)
    }
}

impl Explosive {
    fn fuse(self) -> f64 {
        match self {
            Explosive::OfIgor(kind) => kind.fuse(),
            Explosive::OfAPear => 45.0,
            Explosive::Mine => 480.0,
            Explosive::OfTuberculoz => 64.0,
        }
    }

    fn cycles_of_the_blast(self) -> f64 {
        match self {
            Explosive::OfIgor(kind) => kind.cycles_of_the_blast(),
            Explosive::OfAPear | Explosive::Mine => 0.5,
            Explosive::OfTuberculoz => 16.5,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Bomb {
    explosive: Explosive,
    pub birth: Birth,
    pub body: Body,
    fuse_left: f64,
    blast_left: f64,
    /// Fire does not put the fuse out: once it has burnt out, the bomb explodes again, unless it is green.
    cycles_before_it_explodes_again: Option<f64>,
    bounces: bool,
    /// Igor kicks a flying bomb only once.
    can_be_kicked_in_the_air: bool,
    bounce_to_come: Option<Velocity>,
    cycles_since_kick: f64,
    has_been_planted: bool,
    /// In degrees, to the right.
    lean: f64,
    is_mine_awake: bool,
    /// The boss pushes a bomb only once.
    can_be_pushed: bool,
    is_gone: bool,
}

/// How Igor sends a bomb forward.
#[derive(Clone, Copy, Debug)]
pub struct Kick {
    pub direction: Direction,
    pub climbs_a_step: bool,
    /// Unstable explosives fly further when Igor already goes their way.
    pub has_an_unstable_run_up: bool,
}

impl Bomb {
    pub fn dropped_by_igor(position: Position, kind: BombKind, birth: Birth) -> Bomb {
        Bomb::appearing_at(position, Explosive::OfIgor(kind), birth)
    }

    pub fn left_by_a_kiwi(position: Position, birth: Birth) -> Bomb {
        Bomb::appearing_at(position, Explosive::Mine, birth)
    }

    pub fn thrown_by_a_pear(position: Position, facing: Direction, birth: Birth) -> Bomb {
        let mut bomb = Bomb::appearing_at(position, Explosive::OfAPear, birth);
        bomb.body.velocity = Velocity { x: facing.sign() * THROW, y: -THROW };
        bomb
    }

    pub fn thrown_by_tuberculoz(position: Position, extra_fuse: f64, birth: Birth) -> Bomb {
        let mut bomb = Bomb::appearing_at(position, Explosive::OfTuberculoz, birth);
        bomb.fuse_left += extra_fuse;
        bomb
    }

    pub fn be_pushed_by_the_boss(&mut self, velocity: Velocity, fuse: f64) {
        if self.can_be_pushed {
            self.can_be_pushed = false;
            self.body.velocity = velocity;
            self.fuse_left = fuse;
        }
    }

    pub fn be_pushed_by_a_saw(&mut self, velocity: Velocity) {
        if self.is_exploding() {
            self.cycles_before_it_explodes_again = Some(FUSE_AFTER_A_SAW);
            return;
        }
        self.body.velocity = velocity;
        self.fuse_left = FUSE_AFTER_A_SAW;
    }

    pub fn feel_a_touch(&mut self, stage: &mut Stage) {
        if self.explodes_at_the_slightest_touch() {
            self.explode_before_its_next_picture(stage);
        }
    }

    /// The pictures of the blast only start when the bomb acts, unless its fuse has just burnt out.
    fn explode_before_its_next_picture(&mut self, stage: &mut Stage) {
        self.explode(stage);
        self.blast_left += stage.clock.cycles_per_frame();
    }

    pub fn be_blown_up_by_the_boss(&mut self, stage: &mut Stage) {
        let _only_boss = stage.dice.roll(1);
        self.explode_before_its_next_picture(stage);
    }

    fn appearing_at(position: Position, explosive: Explosive, birth: Birth) -> Bomb {
        let body =
            Body { slides: false, bumps_into_platform_sides: true, ..Body::at(position.lowered(-1.0)) };
        Bomb {
            explosive,
            birth,
            body,
            fuse_left: explosive.fuse(),
            blast_left: explosive.cycles_of_the_blast(),
            cycles_before_it_explodes_again: None,
            bounces: false,
            can_be_kicked_in_the_air: true,
            bounce_to_come: None,
            cycles_since_kick: f64::INFINITY,
            has_been_planted: false,
            lean: 0.0,
            is_mine_awake: false,
            can_be_pushed: true,
            is_gone: false,
        }
    }

    pub fn is_from_igor(&self) -> bool {
        matches!(self.explosive, Explosive::OfIgor(_))
    }

    pub fn position(&self) -> Position {
        self.body.position
    }

    /// In cycles.
    pub fn fuse_left(&self) -> f64 {
        self.fuse_left
    }

    pub fn is_exploding(&self) -> bool {
        self.fuse_left <= 0.0
    }

    pub fn kick(&mut self, kick: Kick, dice: &mut Dice) {
        if !self.can_be_kicked() {
            return;
        }
        if kick.climbs_a_step {
            self.body.position.y -= CELL_SIZE / 2.0 + 1.0;
        }
        let run_up = if kick.has_an_unstable_run_up { RUN_UP_WITH_UNSTABLE_EXPLOSIVES } else { 1.0 };
        self.body.velocity = Velocity { x: kick.direction.sign() * KICK.x * run_up, y: KICK.y };
        self.receive_a_kick(dice);
    }

    pub fn kick_upwards(&mut self, direction: Direction, dice: &mut Dice) {
        if !self.can_be_kicked() {
            return;
        }
        let mut drift = self.body.velocity.x * 2.0;
        if drift.abs() <= LEAST_DRIFT {
            drift = direction.sign() * SMALL_DRIFT;
        }
        self.body.velocity = Velocity { x: drift, y: -UPWARD_KICK };
        self.receive_a_kick(dice);
        self.body.is_stable = false;
    }

    /// By then the last kick is one frame older.
    pub fn can_be_kicked_during_the_next_frame(&self) -> bool {
        let cycles_since_kick = self.cycles_since_kick + MOST_CYCLES_IN_A_FRAME;
        Bomb { cycles_since_kick, ..*self }.can_be_kicked()
    }

    pub fn can_be_kicked(&self) -> bool {
        let was_just_kicked = self.cycles_since_kick <= CYCLES_BETWEEN_KICKS;
        !was_just_kicked && !self.is_exploding() && (self.can_be_kicked_in_the_air || self.body.is_stable)
    }

    fn receive_a_kick(&mut self, dice: &mut Dice) {
        if self.is_from_igor() {
            self.can_be_kicked_in_the_air &= self.body.is_stable;
        } else {
            self.body.velocity.x *= EXTRA_SPEED_OF_KICKED_ENEMY_BOMBS;
        }
        match self.explosive {
            Explosive::OfIgor(_) => {}
            Explosive::OfAPear | Explosive::OfTuberculoz => {
                self.fuse_left += EXTRA_FUSE_OF_KICKED_ENEMY_BOMBS;
            }
            Explosive::Mine => {
                self.wake_the_mine_up();
                self.fuse_left = FUSE_OF_A_KICKED_MINE;
                self.body.velocity.x *= 0.8 + f64::from(dice.roll(10)) / 10.0;
            }
        }
        self.bounce_to_come = None;
        self.bounces = true;
        self.cycles_since_kick = 0.0;
    }

    pub fn update(&mut self, stage: &mut Stage) {
        let cycles = stage.clock.cycles_per_frame();
        if self.is_exploding() {
            self.blast_left -= cycles;
            self.is_gone = self.blast_left <= 0.0;
            self.explode_again_once_the_fuse_has_burnt_out(stage);
            return;
        }
        if let Some(velocity) = self.bounce_to_come.take() {
            self.body.velocity = velocity;
            self.body.is_stable = false;
        }
        self.fuse_left -= cycles;
        if self.is_exploding() {
            self.explode(stage);
            return;
        }
        advance(self, stage);
        self.is_gone |= self.body.is_below_the_screen();
        self.body.stay_inside_the_borders();
        self.lean_while_it_flies();
        self.watch_for_igor(stage);
    }

    fn be_set_off_on(&mut self, contact: Contact, stage: &mut Stage) {
        match contact {
            Contact::Certain => self.be_set_off_by_fire(stage),
            Contact::Possible => stage.breaks_an_unknown_rule = true,
            Contact::Impossible => {}
        }
    }

    fn be_set_off_by_fire(&mut self, stage: &mut Stage) {
        self.cycles_before_it_explodes_again = Some(self.fuse_left);
        self.explode_before_its_next_picture(stage);
    }

    fn explode_again_once_the_fuse_has_burnt_out(&mut self, stage: &mut Stage) {
        let Some(cycles) = &mut self.cycles_before_it_explodes_again else { return };
        *cycles -= stage.clock.cycles_per_frame();
        if *cycles <= 0.0 {
            self.cycles_before_it_explodes_again = None;
            if self.explosive != Explosive::OfIgor(BombKind::Green) {
                self.explode(stage);
            }
        }
    }

    fn watch_for_igor(&mut self, stage: &Stage) {
        self.has_been_planted |= self.body.is_stable;
        let igor = &stage.igor;
        if self.explosive == Explosive::Mine
            && self.has_been_planted
            && !igor.is_dead
            && igor.body.position.is_within(SIGHT_OF_A_MINE, self.body.position)
        {
            self.wake_the_mine_up();
        }
    }

    fn wake_the_mine_up(&mut self) {
        if !self.is_mine_awake {
            self.is_mine_awake = true;
            self.body.velocity.y = -LEAP_OF_A_MINE;
            self.fuse_left = FUSE_OF_A_MINE_THAT_SEES_IGOR;
        }
    }

    fn explode(&mut self, stage: &mut Stage) {
        self.fuse_left = 0.0;
        match self.explosive {
            Explosive::OfIgor(kind) => self.hit_enemies(kind, stage),
            Explosive::OfAPear => self.hit_igor(80.0, 30.0, stage),
            Explosive::Mine if self.is_mine_awake => self.hit_igor(BLAST_RADIUS, 50.0, stage),
            Explosive::Mine => self.is_gone = true,
            Explosive::OfTuberculoz => {
                Enemy::come_out_of_a_bomb(self.body.position, stage);
            }
        }
    }

    fn hit_igor(&self, usual_radius: f64, power: f64, stage: &mut Stage) {
        let radius = usual_radius * self.extra_reach(stage.options);
        let igor = &mut stage.igor;
        if igor.body.position.is_within(radius, self.body.position) {
            igor.die();
            igor.body.undergo_a_blast(self.body.position, radius, power);
        }
    }

    fn extra_reach(&self, options: Options) -> f64 {
        match self.explosive {
            _ if !options.unstable_explosives => 1.0,
            Explosive::Mine => LARGER_REACH_OF_THE_ENEMIES * EVEN_LARGER_REACH_OF_A_MINE,
            Explosive::OfAPear | Explosive::OfTuberculoz => LARGER_REACH_OF_THE_ENEMIES,
            Explosive::OfIgor(_) => 1.0,
        }
    }

    /// It hurts nobody, and does not even take him off the ground.
    fn throw_igor(&self, kind: BombKind, igor: &mut Igor) {
        let origin = self.body.position;
        let place = igor.body.position;
        if !place.is_within(BLAST_RADIUS, origin) {
            return;
        }
        let closeness = 1.0 - place.distance_to(origin) / BLAST_RADIUS;
        igor.knock(KNOCK_AT_THE_EDGE_OF_A_BLAST + EXTRA_KNOCK_AT_ITS_CENTER * closeness);
        let speed = kind.power() * SHARE_THAT_THROWS_IGOR * closeness;
        let angle = (place.y - origin.y).atan2(place.x - origin.x);
        igor.body.velocity = Velocity { x: angle.cos() * speed, y: angle.sin() * speed };
    }

    fn hit_enemies(&self, kind: BombKind, stage: &mut Stage) {
        if stage.options.unstable_explosives {
            self.throw_igor(kind, &mut stage.igor);
        }
        if let Some((cycles, power)) = kind.shaking() {
            stage.shaking.start(cycles, power);
        }
        let hurts_the_boss =
            self.hit_the_bat(stage) || tuberculoz::undergo_a_blast(self.body.position, BLAST_RADIUS, stage);
        let is_of_use =
            hurts_the_boss || stage.enemies.iter().any(|enemy| !enemy.is_dying() && self.reaches(enemy));
        stage.bombs_for_nothing += usize::from(!is_of_use);
        for index in 0..stage.enemies.len() {
            let mut enemy = stage.enemies[index];
            if self.reaches(&enemy) {
                self.hit(&mut enemy, kind, stage);
                stage.enemies[index] = enemy;
            }
        }
        saw::undergo_a_blast(self, kind, stage);
        let spears = stage.level.spears().iter().map(Spear::position);
        let ball_of_fire = stage.ball_of_fire.map(|ball| ball.position());
        for _ in spears.chain(ball_of_fire).filter(|&place| self.blows(place)) {
            kind.roll_for_the_leap_of_someone_who_stays(&mut stage.dice);
        }
        if kind == BombKind::Blue
            && let Some(ball) = stage.ball_of_fire.as_mut().filter(|ball| self.blows(ball.position()))
        {
            ball.feel_the_platforms_below();
        }
        elevator::undergo_a_blast(self.body.position, BLAST_RADIUS, stage);
        portal::undergo_a_blast(self.body.position, BLAST_RADIUS, stage);
        stage.breaks_an_unknown_rule |= stage.level.has_a_secret_to_blow_up(self.body.position, BLAST_RADIUS);
        if kind.scatters_ice() {
            let count = stage.dice.roll(2) as usize + 2;
            scatter(Splinters::Bomb, self.body.position, count, stage);
        }
        if kind == BombKind::Red {
            self.lift_igor(kind, stage);
        }
    }

    /// Tells whether the bat feels it.
    fn hit_the_bat(&self, stage: &mut Stage) -> bool {
        let birth = stage.next_birth();
        let Some(bat) = &mut stage.bat else { return false };
        let is_hit = bat.can_be_hurt() && bat.is_within_the_blast(self.body.position, self.body.is_stable);
        if is_hit {
            bat.undergo_a_blast(birth, &mut stage.shaking);
        }
        is_hit
    }

    fn throw_upwards(&self, body: &mut Body) {
        if body.velocity.y >= 0.0 {
            return;
        }
        body.velocity.y *= 3.0;
        if body.position.is_within(BLAST_RADIUS / 2.0, self.body.position) {
            body.velocity.x *= 0.5;
            body.velocity.y *= 2.0;
        }
    }

    /// Igor jumps much higher from a bomb that explodes under his feet.
    fn lift_igor(&self, kind: BombKind, stage: &mut Stage) {
        let origin = self.body.position;
        let igor = &mut stage.igor.body;
        let (across, down) = if self.body.is_stable { (1.5, 0.5) } else { (0.9, 0.35) };
        let distance = ((igor.position.x - origin.x) * across).hypot((igor.position.y - origin.y) * down);
        if distance <= REACH_OF_A_LIFT {
            igor.velocity.y = igor.velocity.y.min(0.0) - LIFT;
            if igor.velocity.y <= -SPEED_THAT_SHAKES {
                let (cycles, power) = LIFT_SHAKING;
                stage.shaking.start(cycles, power);
            }
        } else if igor.position.is_within(BLAST_RADIUS, origin) {
            igor.undergo_a_blast(origin, BLAST_RADIUS, kind.power());
        }
    }

    fn hit(&self, enemy: &mut Enemy, kind: BombKind, stage: &mut Stage) {
        enemy.join_the_combo_of(Some(self.birth));
        match kind {
            BombKind::Classic | BombKind::Green | BombKind::Red => enemy.freeze(stage),
            BombKind::Black => enemy.die_in_a_blast(stage),
            BombKind::Blue => enemy.knock_with_a_blast(),
        }
        enemy.body.undergo_a_blast(self.body.position, BLAST_RADIUS, kind.power());
        match kind {
            BombKind::Classic | BombKind::Green => {}
            BombKind::Black => enemy.leap_out_of_the_blast(&mut stage.dice),
            BombKind::Blue => enemy.drop_through_the_platform(),
            BombKind::Red => self.throw_upwards(&mut enemy.body),
        }
    }

    fn explodes_at_the_slightest_touch(&self) -> bool {
        self.explosive == Explosive::OfIgor(BombKind::Green) && !self.is_exploding()
    }

    /// As if it were a classic one.
    fn size(&self) -> Size {
        let (width, height) =
            SIZES_OF_A_CLASSIC_BOMB[(self.age() as usize).min(SIZES_OF_A_CLASSIC_BOMB.len() - 1)];
        Size { width, height }
    }

    pub fn contact_with(&self, position: Position, size: Size) -> Contact {
        let (smallest, largest) = self.smallest_and_largest_sizes();
        if self.body.position.overlaps(smallest, position, size) {
            Contact::Certain
        } else if self.body.position.overlaps(largest, position, size) {
            Contact::Possible
        } else {
            Contact::Impossible
        }
    }

    fn smallest_and_largest_sizes(&self) -> (Size, Size) {
        match self.explosive {
            Explosive::OfIgor(kind) if self.is_exploding() => {
                let size = self.size_of_the_blast(kind);
                (size, size)
            }
            Explosive::OfIgor(BombKind::Classic) => self.sizes_among(&bomb_pictures::CLASSIC),
            Explosive::OfIgor(BombKind::Black) => self.sizes_among(&bomb_pictures::BLACK),
            Explosive::OfIgor(BombKind::Blue) => self.sizes_among(&bomb_pictures::BLUE),
            Explosive::OfIgor(BombKind::Green) => (self.size_of_a_green_one(), self.size_of_a_green_one()),
            Explosive::OfIgor(BombKind::Red) => self.sizes_among(&bomb_pictures::RED),
            Explosive::OfAPear | Explosive::Mine | Explosive::OfTuberculoz => SIZES_OF_ANOTHER_BOMB,
        }
    }

    fn sizes_among(&self, pictures: &[Picture]) -> (Size, Size) {
        let picture = &pictures[place_of_the_picture(self.age(), pictures.len())];
        let (width, height, _) = picture.straight;
        if self.lean == 0.0 {
            let size = Size { width, height };
            return (size, size);
        }
        let (widest, highest, its_lean) =
            if self.lean < 0.0 { picture.thrown_to_the_left } else { picture.thrown_to_the_right };
        let progress = self.lean / its_lean;
        let error = if (self.lean - its_lean).abs() <= SAME_LEAN { 0.0 } else { ERROR_ON_ITS_SIZE };
        let size_with = |error: f64| Size {
            width: width + (widest - width) * progress + error,
            height: height + (highest - height) * progress + error,
        };
        (size_with(-error), size_with(error))
    }

    fn size_of_the_blast(&self, kind: BombKind) -> Size {
        let pictures = match kind {
            BombKind::Classic => bomb_pictures::BLAST_OF_A_CLASSIC_BOMB,
            BombKind::Black => bomb_pictures::BLAST_OF_A_BLACK_BOMB,
            BombKind::Blue => bomb_pictures::BLAST_OF_A_BLUE_BOMB,
            BombKind::Green => bomb_pictures::BLAST_OF_A_GREEN_BOMB,
            BombKind::Red => bomb_pictures::BLAST_OF_A_RED_BOMB,
        };
        let age = self.explosive.cycles_of_the_blast() - self.blast_left;
        let (width, height) =
            pictures.get((age / CYCLES_PER_PICTURE).round() as usize).copied().unwrap_or_default();
        Size { width, height }
    }

    fn size_of_a_green_one(&self) -> Size {
        let heights = bomb_pictures::HEIGHTS_OF_A_GREEN_BOMB;
        Size {
            width: bomb_pictures::WIDTH_OF_A_GREEN_BOMB,
            height: heights[place_of_the_picture(self.age(), heights.len())],
        }
    }

    fn age(&self) -> f64 {
        self.explosive.fuse() - self.fuse_left
    }

    fn lean_while_it_flies(&mut self) {
        if self.body.is_stable {
            return;
        }
        let change = PROMPTNESS_TO_LEAN * (SHARPEST_LEAN - self.lean);
        let goes_right = self.body.velocity.x > 0.0;
        let lean = if goes_right { self.lean + change } else { self.lean - change };
        self.lean = lean.clamp(-SHARPEST_LEAN, SHARPEST_LEAN);
    }

    pub fn go_out(&mut self) {
        self.is_gone = true;
    }

    pub fn is_touched_by_fire(&self, cell: Cell, fire: Position, size: Size) -> bool {
        self.can_meet_a_fire_in(cell) && self.body.position.overlaps(self.size(), fire, size)
    }

    pub fn contact_with_the_ball_of_fire(&self, cell: Cell, fire: Position, size: Size) -> Contact {
        if self.can_meet_a_fire_in(cell) { self.contact_with(fire, size) } else { Contact::Impossible }
    }

    fn can_meet_a_fire_in(&self, cell: Cell) -> bool {
        !self.is_exploding() && !self.is_gone && self.occupies(cell)
    }

    pub fn occupies(&self, cell: Cell) -> bool {
        let center = self.body.position.cell();
        cell.is_on_the_screen() && [center, center.left(), center.right(), center.above()].contains(&cell)
    }

    fn touches(&self, enemy: &Enemy) -> bool {
        let position = self.body.position;
        !enemy.is_dying() && !enemy.is_gone && enemy.overlaps(position, self.size_of_a_green_one())
    }

    /// A bomb on the ground spares those who are under its platform.
    pub fn blows(&self, position: Position) -> bool {
        let is_under_the_platform = self.body.is_stable && position.y > self.body.position.y + CELL_SIZE;
        !is_under_the_platform && position.is_within(BLAST_RADIUS, self.body.position)
    }

    fn reaches(&self, enemy: &Enemy) -> bool {
        !enemy.is_gone && self.blows(enemy.body.position)
    }
}

impl Traveller for Bomb {
    fn body(&mut self) -> &mut Body {
        &mut self.body
    }

    fn land(&mut self, _fallen_height: f64, stage: &mut Stage) {
        let rebound = BOUNCE * self.body.velocity.y.abs();
        if self.bounces && rebound >= LOWEST_BOUNCE {
            self.bounce_to_come = Some(Velocity { x: self.body.velocity.x, y: -rebound });
            self.body.ignores_next_gravity = true;
        }
        self.body.settle_on_the_ground(stage);
        if self.bounces {
            self.feel_a_touch(stage);
        }
    }

    fn hit_a_wall(&mut self, _stage: &mut Stage) {
        let bounce = if self.body.has_gone_through_a_bumper { BOUNCE_ON_WALLS_AFTER_A_BUMPER } else { 0.0 };
        self.body.velocity.x *= -bounce;
    }

    fn enter_a_cell(&mut self, stage: &mut Stage) {
        let cell = self.body.position.cell();
        let touches = |enemy: &Enemy| enemy.occupies(cell) && self.touches(enemy);
        if stage.enemies.iter().any(touches)
            || saw::touches(self, stage)
            || ball_of_fire::touches(self, stage)
        {
            self.feel_a_touch(stage);
        }
        saw::meet_bomb(self, stage);
        if fireball::puts_out(self, stage) {
            self.go_out();
        }
        self.be_set_off_on(ball_of_fire::contact_with(self, stage), stage);
        self.body.go_through_teleporters(stage);
        self.body.go_through_bumpers(stage.level);
    }
}

/// The end of the animation is played again until the bomb explodes.
fn place_of_the_picture(age: f64, pictures: usize) -> usize {
    let frames = (age / CYCLES_PER_PICTURE).round() as usize;
    let place = frames.saturating_sub(1);
    if place < pictures {
        place
    } else {
        pictures - PICTURES_PLAYED_AGAIN + (place - pictures) % PICTURES_PLAYED_AGAIN
    }
}

/// Lets time pass for the kicks, before Igor acts.
pub fn forget_old_kicks(bombs: &mut [Bomb], cycles: f64) {
    for bomb in bombs {
        bomb.cycles_since_kick += cycles;
    }
}

/// Sets off the unstable bombs that an enemy touches when it enters a cell. The enemy must be on
/// the stage, because the blast changes it.
pub fn meet_enemy(number: usize, stage: &mut Stage) {
    for index in 0..stage.bombs.len() {
        let mut bomb = stage.bombs[index];
        let enemy = &stage.enemies[number];
        let is_met = bomb.occupies(enemy.body.position.cell()) && bomb.touches(enemy);
        if is_met {
            bomb.feel_a_touch(stage);
            stage.bombs[index] = bomb;
        }
    }
}

pub fn update(index: usize, stage: &mut Stage) {
    let mut bomb = stage.bombs[index];
    if !bomb.is_gone {
        bomb.update(stage);
        stage.bombs[index] = bomb;
    }
}

pub fn set_off(stage: &mut Stage, contact_with: impl Fn(&Bomb) -> Contact) {
    for index in 0..stage.bombs.len() {
        let mut bomb = stage.bombs[index];
        bomb.be_set_off_on(contact_with(&bomb), stage);
        stage.bombs[index] = bomb;
    }
}

/// Sets off the unstable bombs that something touches without burning them.
pub fn graze(stage: &mut Stage, contact_with: impl Fn(&Bomb) -> Contact) {
    for index in 0..stage.bombs.len() {
        let mut bomb = stage.bombs[index];
        if contact_with(&bomb) == Contact::Certain {
            bomb.feel_a_touch(stage);
            stage.bombs[index] = bomb;
        }
    }
}

pub fn clean_up(bombs: &mut Vec<Bomb>) {
    bombs.retain(|bomb| !bomb.is_gone);
}
