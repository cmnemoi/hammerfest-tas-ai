use crate::ball_of_fire;
use crate::bat::fireball;
use crate::body::{Body, Traveller, advance};
use crate::dice::Dice;
use crate::enemy::{Enemy, MOST_EXTRA_LEAP};
use crate::geometry::{CELL_SIZE, Cell, Position, Size, Velocity};
use crate::keys::Direction;
use crate::particle::{Splinters, scatter};
use crate::saw;
use crate::stage::{Birth, Stage};
use crate::{elevator, tuberculoz};

pub const BLAST_RADIUS: f64 = 60.0;
const BOUNCE: f64 = 0.5;
const BOUNCE_ON_WALLS_AFTER_A_BUMPER: f64 = 0.7;
const LOWEST_BOUNCE: f64 = 2.0;
const FUSE_AFTER_A_SAW: f64 = 19.2;
const KICK: Velocity = Velocity { x: 3.5, y: -7.4 };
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
/// How much wider and higher a bomb gets, every six degrees: measured in the real game too.
const GROWTH_OF_A_LEANING_BOMB: [(f64, f64); 6] =
    [(0.0, 0.0), (2.5, 0.9), (5.1, 1.8), (7.5, 2.5), (9.5, 3.2), (11.05, 3.6)];
const DEGREES_BETWEEN_GROWTHS: f64 = 6.0;
const ERROR_ON_ITS_SIZE: f64 = 1.2;
/// Its picture goes through these sizes again and again.
const SMALLEST_BLACK_SIZE: Size = Size { width: 19.0, height: 37.0 };
const LARGEST_BLACK_SIZE: Size = Size { width: 20.2, height: 40.5 };
const AGE_OF_A_GROWN_BLACK_BOMB: f64 = 16.0;
/// Of the other bombs of Igor, whatever they do.
const SMALLEST_COLOURED_SIZE: Size = Size { width: 19.0, height: 21.0 };
const LARGEST_COLOURED_SIZE: Size = Size { width: 66.0, height: 55.0 };
const MOST_CYCLES_IN_A_FRAME: f64 = 1.0;
const SIZE_OF_A_GREEN_BOMB: Size = Size { width: 22.1, height: 21.0 };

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
            BombKind::Classic => 16.5,
            BombKind::Black | BombKind::Red => 18.8,
            BombKind::Blue => 30.8,
            BombKind::Green => 17.2,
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
    /// Fire does not put the fuse out: once it has burnt out, the bomb explodes again.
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

    pub fn be_pushed_by_a_saw(&mut self, velocity: Velocity, stage: &mut Stage) {
        if self.is_exploding() {
            stage.breaks_an_unknown_rule = true;
            return;
        }
        self.body.velocity = velocity;
        self.fuse_left = FUSE_AFTER_A_SAW;
    }

    /// The bomb has yet to move during this frame, which does not count in the length of its blast.
    pub fn be_blown_up_by_the_boss(&mut self, stage: &mut Stage) {
        let _only_boss = stage.dice.roll(1);
        self.explode(stage);
        self.blast_left += stage.clock.cycles_per_frame();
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

    pub fn kick(&mut self, direction: Direction, climbs_a_step: bool, dice: &mut Dice) {
        if !self.can_be_kicked() {
            return;
        }
        if climbs_a_step {
            self.body.position.y -= CELL_SIZE / 2.0 + 1.0;
        }
        self.body.velocity = Velocity { x: direction.sign() * KICK.x, y: KICK.y };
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

    pub fn be_set_off_by_fire(&mut self, stage: &mut Stage) {
        self.cycles_before_it_explodes_again = Some(self.fuse_left);
        self.explode(stage);
        self.blast_left += stage.clock.cycles_per_frame();
    }

    fn explode_again_once_the_fuse_has_burnt_out(&mut self, stage: &mut Stage) {
        let Some(cycles) = &mut self.cycles_before_it_explodes_again else { return };
        *cycles -= stage.clock.cycles_per_frame();
        if *cycles <= 0.0 {
            self.cycles_before_it_explodes_again = None;
            self.explode(stage);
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

    fn hit_igor(&self, radius: f64, power: f64, stage: &mut Stage) {
        let igor = &mut stage.igor;
        if igor.body.position.is_within(radius, self.body.position) {
            igor.die();
            igor.body.undergo_a_blast(self.body.position, radius, power);
        }
    }

    fn hit_enemies(&self, kind: BombKind, stage: &mut Stage) {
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
        for _ in stage.level.spears().iter().filter(|spear| self.blows(spear.position())) {
            kind.roll_for_the_leap_of_someone_who_stays(&mut stage.dice);
        }
        elevator::undergo_a_blast(self.body.position, BLAST_RADIUS, stage);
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
        let (smallest, largest) = match self.explosive {
            Explosive::OfIgor(BombKind::Classic) => (self.size(), self.size()),
            Explosive::OfIgor(BombKind::Black) if self.age() >= AGE_OF_A_GROWN_BLACK_BOMB => {
                (SMALLEST_BLACK_SIZE, LARGEST_BLACK_SIZE)
            }
            _ => return (SMALLEST_COLOURED_SIZE, LARGEST_COLOURED_SIZE),
        };
        if self.lean == 0.0 {
            return (smallest, largest);
        }
        let (wider, higher) = growth_of_a_bomb_that_leans_by(self.lean.abs());
        let grown = |size: Size, error: f64| Size {
            width: size.width + wider + error,
            height: size.height + higher + error,
        };
        (grown(smallest, -ERROR_ON_ITS_SIZE), grown(largest, ERROR_ON_ITS_SIZE))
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
        let is_burning = !self.is_exploding() && !self.is_gone;
        is_burning && self.occupies(cell) && self.body.position.overlaps(self.size(), fire, size)
    }

    pub fn occupies(&self, cell: Cell) -> bool {
        let center = self.body.position.cell();
        cell.is_on_the_screen() && [center, center.left(), center.right(), center.above()].contains(&cell)
    }

    fn touches(&self, enemy: &Enemy) -> bool {
        let position = self.body.position;
        !enemy.is_dying() && !enemy.is_gone && enemy.overlaps(position, SIZE_OF_A_GREEN_BOMB)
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
        if self.bounces && self.explodes_at_the_slightest_touch() {
            self.explode(stage);
        }
    }

    fn hit_a_wall(&mut self, _stage: &mut Stage) {
        let bounce = if self.body.has_gone_through_a_bumper { BOUNCE_ON_WALLS_AFTER_A_BUMPER } else { 0.0 };
        self.body.velocity.x *= -bounce;
    }

    fn enter_a_cell(&mut self, stage: &mut Stage) {
        let cell = self.body.position.cell();
        let touches = |enemy: &Enemy| enemy.occupies(cell) && self.touches(enemy);
        if self.explodes_at_the_slightest_touch() && stage.enemies.iter().any(touches) {
            self.explode(stage);
        }
        saw::meet_bomb(self, stage);
        if fireball::puts_out(self, stage) {
            self.go_out();
        }
        if ball_of_fire::sets_off(self, stage) {
            self.be_set_off_by_fire(stage);
        }
        self.body.go_through_teleporters(stage);
        self.body.go_through_bumpers(stage.level);
    }
}

fn growth_of_a_bomb_that_leans_by(degrees: f64) -> (f64, f64) {
    let place = degrees / DEGREES_BETWEEN_GROWTHS;
    let before = (place as usize).min(GROWTH_OF_A_LEANING_BOMB.len() - 2);
    let (wider, higher) = GROWTH_OF_A_LEANING_BOMB[before];
    let (wider_after, higher_after) = GROWTH_OF_A_LEANING_BOMB[before + 1];
    let progress = place - before as f64;
    (wider + progress * (wider_after - wider), higher + progress * (higher_after - higher))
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
        if bomb.explodes_at_the_slightest_touch() && is_met {
            bomb.explode(stage);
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

pub fn set_off(stage: &mut Stage, is_touched: impl Fn(&Bomb) -> bool) {
    for index in 0..stage.bombs.len() {
        let mut bomb = stage.bombs[index];
        if is_touched(&bomb) {
            bomb.be_set_off_by_fire(stage);
            stage.bombs[index] = bomb;
        }
    }
}

pub fn clean_up(bombs: &mut Vec<Bomb>) {
    bombs.retain(|bomb| !bomb.is_gone);
}
