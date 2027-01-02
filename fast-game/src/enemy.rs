pub mod ball_game;
pub mod crawler;
mod flight;
mod habits;
mod look;
mod moves;
mod raspberry;
mod stomp;

use crate::body::{Body, Traveller, advance};
use crate::bomb::{self, Bomb};
use crate::clock::Friction;
use crate::dice::Dice;
use crate::geometry::{CELL_SIZE, Cell, Position, Size, Velocity};
use crate::igor::Igor;
use crate::keys::Direction;
use crate::level::{EnemyKind, EnemySpawn, Tile};
use crate::ninjutsu::Mark;
use crate::particle::{Splinters, raise_dust, scatter};
use crate::saw;
use crate::shot;
use crate::spear::Spear;
use crate::stage::{Birth, Stage};
use crate::tuberculoz;
use crawler::Crawl;
use flight::Vertical;
use habits::{End, Habits, Projectile, Shooting};
use look::{Gesture, Look};
use raspberry::Journey;

const MOST_ANGER: u32 = 3;
/// Even in a nightmare, whoever gets out of a peel is calm.
const CALM: u32 = 0;
const CLOSE_TO_IGOR: f64 = 110.0;
pub const DEADLY_REACH: f64 = 20.0;
const FREEZE: f64 = 160.0;
const KNOCK_OF_A_BLAST: f64 = KNOCK * 0.75;
const DRIFT_LEFT_BY_A_BLUE_BOMB: f64 = 0.3;
const LEAP_BEFORE_THE_DROP: f64 = 6.0;
pub const MOST_EXTRA_LEAP: i32 = 20;
const KNOCK: f64 = 120.0;
const FALL_FACTOR_OF_ICE: f64 = 2.3;
const FALL_FACTOR_WHEN_KNOCKED: f64 = 1.5;
const FALL_FACTOR_OF_THE_DEAD: f64 = 1.75;
const LEAP_OF_THE_DEAD: f64 = 10.0;
pub const DEADLY_SPEED: f64 = 4.0;
const KNOCKING_SPEED: f64 = 2.0;
const DUSTY_FALL: f64 = 80.0;
const SPEED_THAT_CRACKS_ICE: f64 = 4.0;
const CYCLES_BETWEEN_CRACKS: f64 = 10.0;
const CRACK_SHAKING: (f64, f64) = (6.4, 2.0);
const DEATH_SHAKING: (f64, f64) = (10.0, 3.0);
const SPEED_THAT_LEAVES_A_TRAIL: f64 = 2.0;
const ROLLS_PER_TRAIL_SPARK: usize = 5;
const OVERHEATING: f64 = 32.0;
const ROLLS_WHEN_OVERHEATING: usize = 2;
const EXPLOSION_RADIUS: f64 = 100.0;
const EXPLOSION_RADIUS_OF_UNSTABLE_EXPLOSIVES: f64 = 160.0;
const EXPLOSION_POWER: f64 = 30.0;
const LONGEST_WALK_IN_A_CELL: f64 = 2.0 * CELL_SIZE;
const HIGHEST_LEAP_OF_A_KNOCKED_LYCHEE: f64 = 11.4;
const MOST_DRIFT_OF_THE_PEEL: i32 = 20;
const REACH_OF_A_KIWI: f64 = 22.0;
const RESISTANCE_OF_THE_HEAVY_ONES: f64 = 2.0;
const HEIGHT_OF_THE_SMALL_ONES: f64 = -10.0;
const LEAP_OUT_OF_A_BOMB: f64 = 10.0;
const DIZZINESS_OUT_OF_A_BOMB: f64 = 32.0;
const PLACE_UNDER_A_BOMB: f64 = 10.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Condition {
    Healthy,
    Frozen {
        left: f64,
    },
    Knocked {
        left: f64,
    },
    /// Killed, but still falling out of the screen. The level is not over yet.
    Dying,
}

/// What an enemy will do once its delay is over.
#[derive(Clone, Copy, Debug)]
enum Plan {
    Move { velocity: Velocity, delay: f64 },
    Shoot { shooting: Shooting, delay: f64 },
    WalkAgain { delay: f64 },
    WalkBack { delay: f64 },
}

#[derive(Clone, Copy, Debug)]
pub struct Enemy {
    number: usize,
    pub birth: Birth,
    habits: Habits,
    look: Look,
    pub body: Body,
    facing: Direction,
    pub condition: Condition,
    plan: Option<Plan>,
    /// How long before the explosion, once it is certain.
    fuse_left: Option<f64>,
    anger: u32,
    has_looked_for_igor: bool,
    is_near_igor: bool,
    /// Who got out of its peel.
    child: Option<usize>,
    ball_player: Option<ball_game::Player>,
    /// Until it dies, for an enemy that goes round the platforms.
    crawl: Option<Crawl>,
    /// Of a raspberry in pieces.
    journey: Option<Journey>,
    is_about_to_stomp: bool,
    cycles_before_shooting: f64,
    cycles_before_next_crack: f64,
    /// After a blue bomb, the enemy falls through platforms down to this height.
    lands_only_below: Option<f64>,
    last_look_around: Option<LookAround>,
    /// The bomb to blame for its state.
    culprit: Option<Birth>,
    /// Tuberculoz counts the dead among its oranges, which rolls a die.
    belongs_to_tuberculoz: bool,
    pub mark: Option<Mark>,
    pub is_gone: bool,
}

/// An enemy looks around when it enters a cell.
#[derive(Clone, Copy, Debug)]
struct LookAround {
    cell: Cell,
    distance_walked_since: f64,
}

pub fn update(index: usize, stage: &mut Stage) {
    if stage.enemies[index].is_gone {
        return;
    }
    let mut enemy = stage.enemies[index];
    enemy.update(stage);
    stage.enemies[index] = enemy;
}

/// Things touch each other when one of them enters a cell that the other occupies.
pub fn meet_igor(igor: &mut Igor, stage: &Stage) {
    let cell = igor.body.position.cell();
    if stage.enemies.iter().any(|enemy| enemy.occupies(cell) && enemy.kills(igor))
        || stage
            .level
            .spears()
            .iter()
            .any(|spear| spear.occupies(cell) && spear.is_deadly_at(igor.body.position))
    {
        igor.die();
    }
}

impl Enemy {
    pub fn appear(number: usize, spawn: EnemySpawn, anger: u32, dice: &mut Dice) -> Enemy {
        Enemy::appear_at(spawn.cell.standing_position(), spawn.kind, anger, Birth::AT_THE_START, number, dice)
    }

    pub fn ambushing(number: usize, spawn: EnemySpawn, anger: u32, birth: Birth, dice: &mut Dice) -> Enemy {
        Enemy::appear_at(spawn.cell.standing_position(), spawn.kind, anger, birth, number, dice)
    }

    fn appear_at(
        position: Position,
        kind: EnemyKind,
        anger: u32,
        birth: Birth,
        number: usize,
        dice: &mut Dice,
    ) -> Enemy {
        let habits = Habits::of(kind);
        let side = dice.roll_a_side();
        let goes_left = side < 0.0 || habits.starts_to_the_left;
        let facing = if goes_left { Direction::Left } else { Direction::Right };
        let mut enemy = Enemy::born_at(position.lowered(-1.0), kind, number, facing);
        enemy.birth = birth;
        if anger > 0 {
            enemy.look.get_angry();
        }
        enemy.body.stay_inside_the_borders();
        if habits.flies {
            enemy.take_off();
        }
        if habits.stomps {
            enemy.body.resistance_to_blasts = RESISTANCE_OF_THE_HEAVY_ONES;
            enemy.body.ground_friction = Friction::GroundUnderPineapples;
        }
        // Those who fly take off before they get angry.
        enemy.anger = anger;
        enemy
    }

    fn born_at(position: Position, kind: EnemyKind, number: usize, facing: Direction) -> Enemy {
        let habits = Habits::of(kind);
        Enemy {
            number,
            birth: Birth::AT_THE_START,
            habits,
            look: Look::of(kind),
            body: Body::at(position),
            facing,
            condition: Condition::Healthy,
            plan: None,
            fuse_left: None,
            anger: CALM,
            has_looked_for_igor: false,
            is_near_igor: false,
            child: None,
            ball_player: habits.plays_ball().then_some(ball_game::Player::WITHOUT_THE_BALL),
            crawl: None,
            journey: None,
            is_about_to_stomp: false,
            cycles_before_shooting: habits.shooting.map_or(0.0, |shooting| shooting.truce),
            cycles_before_next_crack: 0.0,
            lands_only_below: None,
            last_look_around: None,
            culprit: None,
            belongs_to_tuberculoz: false,
            mark: None,
            is_gone: false,
        }
    }

    pub fn come_out_of_a_bomb(bomb: Position, stage: &mut Stage) {
        let (birth, number) = (stage.next_birth(), stage.enemies.len());
        let place = bomb.lowered(PLACE_UNDER_A_BOMB);
        let least_anger = stage.options.anger_of_the_enemies_at_first();
        let mut orange =
            Enemy::appear_at(place, EnemyKind::Orange, least_anger, birth, number, &mut stage.dice);
        orange.belongs_to_tuberculoz = true;
        orange.anger = least_anger.max(tuberculoz::anger_of_the_oranges(stage));
        if orange.anger > CALM {
            orange.look.get_angry();
        }
        orange.body.velocity.y = -LEAP_OUT_OF_A_BOMB;
        orange.knock(DIZZINESS_OUT_OF_A_BOMB);
        stage.enemies.push(orange);
    }

    pub fn takes_the_wind(&self) -> bool {
        !self.is_gone && !self.is_dying() && !self.is_frozen()
    }

    pub fn is_a_fast_block_of_ice(&self) -> bool {
        self.is_frozen() && self.body.velocity.x.hypot(self.body.velocity.y) >= DEADLY_SPEED
    }

    pub fn be_run_over(&mut self, drift: f64, stage: &mut Stage) {
        self.shatter(stage);
        self.die(Some(drift), &mut stage.dice);
    }

    pub fn be_shaken_by_the_boss(&mut self) {
        self.knock_for(KNOCK);
    }

    pub fn hurry_up(&mut self) {
        self.get_angrier();
        if self.crawl.is_some() {
            self.crawl_at_its_speed();
            return;
        }
        self.keep_flying();
        self.walk();
    }

    pub fn is_angry(&self) -> bool {
        self.anger > CALM
    }

    pub fn number(&self) -> usize {
        self.number
    }

    /// Who got out of this peel, among the enemies of the game.
    pub fn child(&self) -> Option<usize> {
        self.child
    }

    /// Called before anyone moves.
    /// A blast takes its peel off.
    pub fn has_a_peel(&self) -> bool {
        self.habits.end == End::NewSkin
    }

    /// Even under the last platform, as long as nothing hits it.
    pub fn holds_on_to_the_platforms(&self) -> bool {
        self.crawl.is_some() && self.is_healthy()
    }

    pub fn start_a_frame(&mut self) {
        self.look.start_a_frame();
    }

    /// With ninjutsu, all the others vanish once it is killed.
    pub fn has_the_skull(&self) -> bool {
        self.mark == Some(Mark::Skull)
    }

    pub fn is_dying(&self) -> bool {
        self.condition == Condition::Dying
    }

    /// Once dying, only the bomb that killed it counts.
    pub fn join_the_combo_of(&mut self, bomb: Option<Birth>) {
        if !self.is_dying() {
            self.culprit = bomb;
        }
    }

    /// Whoever is knocked is not knocked any more once frozen.
    pub fn freeze(&mut self, stage: &mut Stage) {
        if self.is_dying() {
            self.weigh_more();
            return;
        }
        if self.habits.end == End::NewSkin {
            self.lose_its_peel(stage);
            return;
        }
        self.put_itself_together();
        self.be_caught_by_ice(stage);
        self.condition = Condition::Frozen { left: FREEZE };
        self.body.fall_factor = FALL_FACTOR_OF_ICE;
        self.weigh_more();
        self.body.slides = true;
        self.body.bumps_into_platform_sides = true;
        let still_goes_through_the_platform = self.habits.end == End::Explosion;
        self.body.ignores_next_platform &= still_goes_through_the_platform;
        self.plan = None;
        self.look.change_to(Gesture::Frozen);
        if self.is_flying() {
            self.body.is_caught_in_flight = true;
            self.stop_flying();
        }
        if self.habits.end == End::Explosion && self.fuse_left.is_none() {
            self.overheat(&mut stage.dice);
            self.condition = Condition::Healthy;
            self.body.bumps_into_platform_sides = false;
        }
    }

    fn lose_its_peel(&mut self, stage: &mut Stage) {
        if self.child.is_some() {
            return;
        }
        stage.breaks_an_unknown_rule |= !stage.level.fixes().peels_that_stay;
        let number = stage.enemies.len();
        self.child = Some(number);
        self.is_gone = true;
        let position = self.body.position.shifted(CELL_SIZE / 2.0);
        let birth = stage.next_birth();
        let mut child =
            Enemy::appear_at(position, EnemyKind::PeeledLychee, CALM, birth, number, &mut stage.dice);
        child.get_angrier();
        child.facing = self.facing;
        child.mark = self.mark.take();
        child.look.change_to(Gesture::TakingAim);
        stage.enemies.push(child);
        let count = stage.dice.roll(3) as usize + 5;
        let rise = f64::from(stage.dice.roll(MOST_DRIFT_OF_THE_PEEL));
        let drift = f64::from(stage.dice.roll(MOST_DRIFT_OF_THE_PEEL)) * stage.dice.roll_a_side();
        let origin = Position { x: self.body.position.x + drift, y: self.body.position.y - rise };
        scatter(Splinters::Peel, origin, count, stage);
    }

    fn overheat(&mut self, dice: &mut Dice) {
        if self.fuse_left.is_none() {
            self.halt();
            dice.skip(ROLLS_WHEN_OVERHEATING);
            self.plan = None;
            self.fuse_left = Some(OVERHEATING);
            self.look.change_to(Gesture::Overheating);
        }
    }

    fn burn_the_fuse(&mut self, cycles: f64, stage: &mut Stage) {
        let Some(fuse_left) = &mut self.fuse_left else { return };
        *fuse_left -= cycles;
        if *fuse_left <= 0.0 {
            self.explode(stage);
        }
    }

    fn explode(&mut self, stage: &mut Stage) {
        let origin = self.body.position;
        let radius = if stage.options.unstable_explosives {
            EXPLOSION_RADIUS_OF_UNSTABLE_EXPLOSIVES
        } else {
            EXPLOSION_RADIUS
        };
        if stage.igor.body.position.is_within(radius, origin) {
            stage.igor.die();
            stage.igor.body.undergo_a_blast(origin, radius, EXPLOSION_POWER);
        }
        let metal = stage.dice.roll(4) as usize + 5;
        scatter(Splinters::Metal, origin, metal, stage);
        let sparks = stage.dice.roll(4) as usize;
        scatter(Splinters::Fire, origin, sparks, stage);
        self.is_gone = true;
        stage.combos.count_a_death(self.culprit);
    }

    fn update(&mut self, stage: &mut Stage) {
        let cycles = stage.clock.cycles_per_frame();
        if self.crawl.is_some() {
            return self.update_the_crawler(cycles, stage);
        }
        if stage.level.fixes().fruits_stuck_in_a_column {
            self.look_around_again_when_stuck(stage);
        }
        if self.habits.crawls {
            stage.choose_igor();
        }
        self.cycles_before_next_crack -= cycles;
        self.wait_for_its_pieces_or_fear_the_bombs(stage);
        self.shoot_if_wanted(cycles, stage);
        self.look_for_igor(stage);
        self.recover(cycles, stage);
        self.follow_the_plan(cycles, stage);
        self.burn_the_fuse(cycles, stage);
        if self.is_gone {
            return;
        }
        self.look.animate(cycles);
        let has_recovered_from_its_leap =
            self.habits.stomps && self.look.gesture() == Gesture::Shooting && self.look.has_finished();
        if self.is_used_to_its_new_skin() || has_recovered_from_its_leap {
            self.look.change_to(Gesture::Walking);
            self.walk();
        }
        if self.fuse_left.is_some() && !self.body.is_stable {
            self.body.velocity.x = 0.0;
        }
        advance(self, stage);
        self.fall_out_of_the_level(stage);
        let is_an_empty_peel = self.child.is_some();
        if is_an_empty_peel {
            return;
        }
        if self.habits.end == End::NewSkin && matches!(self.condition, Condition::Knocked { .. }) {
            self.body.velocity.y = self.body.velocity.y.max(-HIGHEST_LEAP_OF_A_KNOCKED_LYCHEE);
        }
        self.body.stay_inside_the_borders();
        self.land_again_once_low_enough();
        self.keep_flying();
        self.leave_a_trail(stage);
        self.face_the_way();
        self.look_like_falling();
        self.get_ready_to_throw(cycles, stage);
    }

    /// It walks to and fro in a hole of one cell.
    fn look_around_again_when_stuck(&mut self, stage: &mut Stage) {
        let (cell, is_ready) = (self.body.position.cell(), self.is_ready());
        let Some(look_around) = self.last_look_around.as_mut().filter(|last| is_ready && last.cell == cell)
        else {
            return;
        };
        if look_around.distance_walked_since > LONGEST_WALK_IN_A_CELL {
            self.enter_a_cell(stage);
        } else {
            look_around.distance_walked_since += self.body.velocity.x.abs();
        }
    }

    fn land_again_once_low_enough(&mut self) {
        if self.lands_only_below.is_some_and(|height| self.body.position.y >= height) && !self.is_dying() {
            self.body.lands_on_platforms = true;
            self.lands_only_below = None;
        }
    }

    fn fall_out_of_the_level(&mut self, stage: &mut Stage) {
        if !self.body.is_below_the_screen() {
            return;
        }
        if self.habits.end == End::TwoSmallOnes {
            self.leave_two_small_ones(stage);
        }
        self.leave_the_ball_to_another(stage);
        let (cycles, power) = DEATH_SHAKING;
        stage.shaking.start(cycles, power);
        self.condition = Condition::Dying;
        self.is_gone = true;
        stage.combos.count_a_death(self.culprit);
    }

    fn leave_two_small_ones(&self, stage: &mut Stage) {
        for side in [-1.0, 1.0] {
            let x = self.body.position.x + side * CELL_SIZE + CELL_SIZE / 2.0;
            let position = Position { x, y: HEIGHT_OF_THE_SMALL_ONES };
            let (birth, number) = (stage.next_birth(), stage.enemies.len());
            let kind = EnemyKind::SmallApricot;
            let anger = stage.options.anger_of_the_enemies_at_first();
            let small_one = Enemy::appear_at(position, kind, anger, birth, number, &mut stage.dice);
            stage.enemies.push(small_one);
        }
    }

    /// Enemies that take aim want to shoot, except the peeled lychees.
    fn is_used_to_its_new_skin(&self) -> bool {
        self.look.gesture() == Gesture::Aiming && self.plan.is_none()
    }

    fn look_like_falling(&mut self) {
        if self.is_healthy()
            && !self.habits.flies
            && !self.body.is_stable
            && self.look.gesture() == Gesture::Walking
        {
            self.look.change_to(Gesture::InTheAir);
        }
    }

    fn look_for_igor(&mut self, stage: &mut Stage) {
        if !self.has_looked_for_igor {
            stage.choose_igor();
            self.has_looked_for_igor = true;
        }
        let sight = CLOSE_TO_IGOR * f64::from(self.anger + 1);
        self.is_near_igor =
            self.is_healthy() && self.body.position.is_within(sight, stage.igor.body.position);
    }

    fn recover(&mut self, cycles: f64, stage: &mut Stage) {
        let was_stunned = self.is_stunned();
        match self.condition {
            Condition::Frozen { left } if left <= cycles => self.melt(),
            Condition::Frozen { left } => self.condition = Condition::Frozen { left: left - cycles },
            Condition::Knocked { left } if left <= cycles => self.wake_up(),
            Condition::Knocked { left } => self.condition = Condition::Knocked { left: left - cycles },
            Condition::Healthy | Condition::Dying => {}
        }
        if was_stunned && self.is_healthy() {
            self.grip_a_platform(stage);
        }
    }

    fn melt(&mut self) {
        self.get_angrier();
        self.body.slides = false;
        self.wake_up();
    }

    fn get_angrier(&mut self) {
        self.anger = (self.anger + 1).min(MOST_ANGER);
        self.look.get_angry();
    }

    fn wake_up(&mut self) {
        self.condition = Condition::Healthy;
        self.body.fall_factor = 1.0;
        self.body.bumps_into_platform_sides = false;
        self.plan = None;
        if self.habits.flies {
            self.take_off();
            return;
        }
        if self.habits.crawls {
            return;
        }
        self.walk();
        if !self.body.is_stable {
            self.look.change_to(Gesture::InTheAir);
        }
    }

    fn follow_the_plan(&mut self, cycles: f64, stage: &mut Stage) {
        let Some(plan) = &mut self.plan else { return };
        let (Plan::Move { delay, .. }
        | Plan::Shoot { delay, .. }
        | Plan::WalkAgain { delay }
        | Plan::WalkBack { delay }) = plan;
        *delay -= cycles;
        if *delay > 0.0 {
            return;
        }
        match self.plan.take() {
            Some(Plan::Move { velocity, .. }) => self.start_moving(velocity),
            Some(Plan::Shoot { shooting, .. }) => {
                self.halt();
                self.look.change_to(Gesture::Shooting);
                self.shoot(shooting, stage);
            }
            Some(Plan::WalkAgain { .. }) if self.is_ready() => self.start_moving(self.walking_velocity()),
            Some(Plan::WalkBack { .. }) if self.is_ready() => {
                self.facing = self.facing.opposite();
                self.start_moving(self.walking_velocity());
            }
            Some(Plan::WalkAgain { .. } | Plan::WalkBack { .. }) | None => {}
        }
    }

    fn shoot(&mut self, shooting: Shooting, stage: &mut Stage) {
        self.plan = Some(Plan::WalkAgain { delay: shooting.rest });
        match shooting.projectile {
            Projectile::Pip => shot::spit_a_pip(self.body.position, self.facing, stage),
            Projectile::Zest => shot::throw_a_zest(self.body.position, stage),
            Projectile::Ball => self.throw_the_ball(stage),
            Projectile::Itself => self.fall_to_pieces(stage),
            Projectile::PearBomb => {
                self.plan = Some(Plan::WalkBack { delay: shooting.rest });
                let birth = stage.next_birth();
                stage.bombs.push(Bomb::thrown_by_a_pear(self.body.position, self.facing, birth));
            }
            Projectile::Mine => {
                let place = self.body.position.shifted(self.facing.sign() * REACH_OF_A_KIWI);
                let birth = stage.next_birth();
                stage.bombs.push(Bomb::left_by_a_kiwi(place, birth));
            }
        }
    }

    fn start_moving(&mut self, velocity: Velocity) {
        self.body.velocity = velocity;
        if velocity.y == 0.0 {
            self.look.change_to(Gesture::Walking);
        } else {
            self.body.is_stable = false;
            self.look.change_to(Gesture::InTheAir);
        }
    }

    fn shoot_if_wanted(&mut self, cycles: f64, stage: &mut Stage) {
        if self.cycles_before_shooting > 0.0 {
            self.cycles_before_shooting -= cycles;
        }
        let Some(shooting) = self.habits.shooting else { return };
        let can_shoot = self.cycles_before_shooting <= 0.0 && self.is_ready();
        if can_shoot && stage.dice.roll(1000) < shooting.chance {
            if self.habits.plays_ball() && !self.finds_a_target(stage) {
                return;
            }
            self.take_aim();
        }
    }

    fn take_aim(&mut self) {
        let Some(shooting) = self.habits.shooting else { return };
        self.plan = Some(Plan::Shoot { shooting, delay: shooting.aiming });
        self.halt();
        self.look.change_to(Gesture::TakingAim);
    }

    fn walk(&mut self) {
        if self.is_ready() && self.look.gesture() != Gesture::TakingAim {
            self.plan = Some(Plan::Move { velocity: self.walking_velocity(), delay: 0.0 });
            self.look.change_to(Gesture::Walking);
        }
    }

    fn walking_velocity(&self) -> Velocity {
        Velocity { x: self.facing.sign() * self.speed(), y: 0.0 }
    }

    fn speed(&self) -> f64 {
        self.habits.speed * (1.0 + self.habits.extra_speed_per_anger * f64::from(self.anger))
    }

    fn halt(&mut self) {
        if !self.is_stunned() {
            self.body.velocity.x = 0.0;
        }
        self.body.velocity.y = 0.0;
    }

    fn turn_back(&mut self) {
        self.body.velocity.x = -self.body.velocity.x;
        if !self.is_stunned() {
            self.facing = self.facing.opposite();
        }
    }

    fn face_the_way(&mut self) {
        if self.is_stunned() || self.habits.flies {
            return;
        }
        if self.body.velocity.x < 0.0 {
            self.facing = Direction::Left;
        } else if self.body.velocity.x > 0.0 {
            self.facing = Direction::Right;
        }
    }

    /// Sparks behind the ice: nobody touches them, but each one rolls dice.
    fn leave_a_trail(&self, stage: &mut Stage) {
        if self.is_frozen() && self.body.is_stable && self.body.velocity.x.abs() > SPEED_THAT_LEAVES_A_TRAIL {
            let sparks = stage.dice.roll(5) as usize + 2;
            stage.dice.skip(sparks * ROLLS_PER_TRAIL_SPARK);
        }
    }

    fn is_ready(&self) -> bool {
        self.is_healthy()
            && self.body.is_stable
            && self.plan.is_none()
            && !self.is_about_to_stomp
            && self.journey.is_none()
    }

    fn is_healthy(&self) -> bool {
        self.condition == Condition::Healthy && self.fuse_left.is_none()
    }

    fn is_frozen(&self) -> bool {
        matches!(self.condition, Condition::Frozen { .. })
    }

    fn is_stunned(&self) -> bool {
        matches!(self.condition, Condition::Frozen { .. } | Condition::Knocked { .. })
    }

    pub fn overlaps(&self, position: Position, size: Size) -> bool {
        self.body.position.overlaps(self.size(), position, size)
    }

    /// Enemies occupy one more cell than the others, under their feet.
    pub fn occupies(&self, cell: Cell) -> bool {
        let feet = self.body.position.cell();
        !self.is_gone
            && cell.is_on_the_screen()
            && [feet, feet.left(), feet.right(), feet.above(), feet.below()].contains(&cell)
    }

    /// Only a crawler reaches further than its picture.
    fn kills(&self, igor: &Igor) -> bool {
        self.is_healthy()
            && self.body.position.is_within(self.reach(), igor.body.position)
            && (self.crawl.is_none() || igor.overlaps(self.body.position, self.size()))
    }

    fn meet_everyone(&mut self, stage: &mut Stage) {
        if stage.igor.occupies(self.body.position.cell()) && self.kills(&stage.igor) {
            stage.igor.die();
        }
        self.meet_the_spears(stage);
        saw::meet_enemy(self, stage);
        self.meet_other_enemies(stage);
        shot::meet_enemy(self, stage);
        stage.enemies[self.number] = *self;
        bomb::meet_enemy(self.number, stage);
        *self = stage.enemies[self.number];
    }

    fn meet_the_spears(&mut self, stage: &mut Stage) {
        let cell = self.body.position.cell();
        let touches = |spear: &Spear| spear.occupies(cell) && spear.overlaps(self.body.position, self.size());
        if !self.is_dying() && stage.level.spears().iter().any(touches) {
            self.shatter(stage);
            self.die(None, &mut stage.dice);
        }
    }

    fn meet_other_enemies(&mut self, stage: &mut Stage) {
        let mut kills_a_stunned_crawler = false;
        let cell = self.body.position.cell();
        let own_number = self.number;
        for other in stage.enemies.iter_mut().filter(|other| other.number != own_number) {
            let is_touching = other.occupies(cell)
                && !other.is_dying()
                && !self.is_dying()
                && self.overlaps(other.body.position, other.size());
            if is_touching {
                kills_a_stunned_crawler |=
                    self.kills_a_stunned_crawler(other) || other.kills_a_stunned_crawler(self);
                self.strike(other, &mut stage.dice);
                other.strike(self, &mut stage.dice);
            }
        }
        stage.breaks_an_unknown_rule |= kills_a_stunned_crawler;
    }

    /// It looks for a platform before it dies: this rule has not been written.
    fn kills_a_stunned_crawler(&self, other: &Enemy) -> bool {
        self.is_a_fast_block_of_ice() && other.crawl.is_some() && !other.is_healthy() && !other.is_frozen()
    }

    /// A block of ice kills or knocks what it runs into.
    fn strike(&self, other: &mut Enemy, dice: &mut Dice) {
        if !self.is_frozen() || other.is_frozen() {
            return;
        }
        let Velocity { x, y } = self.body.velocity;
        let speed = x.hypot(y);
        if speed >= KNOCKING_SPEED {
            other.join_the_combo_of(self.culprit);
        }
        if speed >= DEADLY_SPEED {
            other.die(Some(x), dice);
        } else if speed >= KNOCKING_SPEED {
            other.knock(KNOCK);
        }
    }

    /// Whether it is a block of ice fast enough to hurt what it runs into.
    pub fn strikes(&self) -> bool {
        self.is_frozen() && self.body.velocity.x.hypot(self.body.velocity.y) >= KNOCKING_SPEED
    }

    pub fn size(&self) -> Size {
        self.size_of_a_crawler().unwrap_or_else(|| self.look.size())
    }

    pub fn die_in_a_blast(&mut self, stage: &mut Stage) {
        stage.breaks_an_unknown_rule |= self.crawl.is_some() && !self.is_healthy();
        self.shatter(stage);
        if !self.is_dying() {
            self.die(Some(0.0), &mut stage.dice);
        }
    }

    /// The ice around a frozen enemy that dies flies into pieces.
    fn shatter(&self, stage: &mut Stage) {
        if self.is_frozen() {
            let count = stage.dice.roll(3) as usize + 2;
            scatter(Splinters::Bomb, self.body.position, count, stage);
        }
    }

    pub fn leap_out_of_the_blast(&mut self, dice: &mut Dice) {
        self.body.velocity.y = -LEAP_OF_THE_DEAD - f64::from(dice.roll(MOST_EXTRA_LEAP));
    }

    pub fn knock_with_a_blast(&mut self) {
        self.knock_for(KNOCK_OF_A_BLAST);
    }

    pub fn knock_for(&mut self, cycles: f64) {
        if self.is_dying() {
            self.body.fall_factor = FALL_FACTOR_WHEN_KNOCKED;
            self.weigh_more();
            return;
        }
        if self.is_frozen() {
            self.melt();
        }
        self.knock(cycles);
    }

    pub fn drop_through_the_platform(&mut self) {
        self.body.velocity.x *= DRIFT_LEFT_BY_A_BLUE_BOMB;
        self.body.velocity.y = -LEAP_BEFORE_THE_DROP;
        if !self.is_dying() {
            self.body.lands_on_platforms = false;
            self.lands_only_below = Some(self.body.position.y + CELL_SIZE * 1.5);
        }
    }

    /// Without a given drift, the enemy goes anywhere.
    fn die(&mut self, drift: Option<f64>, dice: &mut Dice) {
        match self.habits.end {
            End::Explosion => return self.overheat(dice),
            End::NewSkin if self.is_stunned() => return,
            End::NewSkin => return self.knock(KNOCK),
            End::Ordinary | End::TwoSmallOnes => {}
        }
        let drift = drift.unwrap_or_else(|| f64::from(dice.roll(200)) / 10.0 * dice.roll_a_side());
        if self.belongs_to_tuberculoz {
            let _only_boss = dice.roll(1);
        }
        self.put_itself_together();
        self.body.slides &= !self.is_frozen();
        self.condition = Condition::Dying;
        self.is_about_to_stomp = false;
        self.body.velocity = Velocity { x: drift, y: -LEAP_OF_THE_DEAD };
        self.body.has_substance = false;
        self.body.fall_factor = FALL_FACTOR_OF_THE_DEAD;
        if self.habits.flies {
            self.stop_flying();
        }
        self.plan = None;
        self.let_the_platform_go();
        self.crawl = None;
    }

    fn knock(&mut self, cycles: f64) {
        self.put_itself_together();
        self.let_the_platform_go();
        self.condition = Condition::Knocked { left: cycles };
        self.body.fall_factor = FALL_FACTOR_WHEN_KNOCKED;
        self.weigh_more();
        self.body.bumps_into_platform_sides = true;
        self.body.ignores_next_platform = false;
        self.plan = None;
        self.look.change_to(Gesture::Knocked);
        if self.habits.flies {
            self.stop_flying();
        }
    }

    fn crack(&mut self, stage: &mut Stage) {
        if !self.is_frozen() || self.body.velocity.x.abs() < SPEED_THAT_CRACKS_ICE {
            return;
        }
        if self.cycles_before_next_crack <= 0.0 {
            let (cycles, power) = CRACK_SHAKING;
            stage.shaking.start(cycles, power);
            let count = stage.dice.roll(4) as usize + 1;
            scatter(Splinters::Enemy, self.body.position, count, stage);
            self.cycles_before_next_crack = CYCLES_BETWEEN_CRACKS;
        }
        if self.body.is_stable {
            raise_dust(&mut stage.dice);
        }
    }
}

impl Traveller for Enemy {
    fn body(&mut self) -> &mut Body {
        &mut self.body
    }

    fn hit_a_wall(&mut self, stage: &mut Stage) {
        if self.is_flying() {
            return self.bounce_on_a_wall(self.facing.opposite());
        }
        if self.habits.flies || self.habits.crawls {
            if stage.level.tile_at(self.body.position.cell()) != Tile::Wall {
                self.body.velocity.x = -self.body.velocity.x;
            }
            return;
        }
        self.shake_the_wall(stage);
        self.climb_if_possible(stage);
        let is_inside_a_wall = stage.level.tile_at(self.body.position.cell()) == Tile::Wall;
        let can_turn_back = !self.is_healthy() || self.body.is_stable;
        if !self.body.ends_its_travel && !is_inside_a_wall && can_turn_back {
            self.turn_back();
        }
        self.crack(stage);
    }

    fn hit_a_ceiling(&mut self) {
        self.bounce_towards(Vertical::Down);
    }

    fn land(&mut self, fallen_height: f64, stage: &mut Stage) {
        if self.is_flying() {
            return self.bounce_towards(Vertical::Up);
        }
        self.body.is_caught_in_flight = false;
        self.body.settle_on_the_ground(stage);
        if self.is_frozen() {
            let count = stage.dice.roll(3) as usize + 2;
            scatter(Splinters::Enemy, self.body.position, count, stage);
            if fallen_height >= DUSTY_FALL {
                raise_dust(&mut stage.dice);
            }
        }
        if self.habits.crawls {
            self.land_like_a_crawler(fallen_height, stage);
        } else if !self.habits.flies {
            self.halt();
            self.walk();
        }
        self.splash_after_a_fall(fallen_height, stage);
        self.shake_the_ground(stage);
    }

    fn think(&mut self, stage: &mut Stage) {
        self.leap_if_wanted(stage);
    }

    fn enter_a_cell(&mut self, stage: &mut Stage) {
        let cell = self.body.position.cell();
        self.last_look_around = Some(LookAround { cell, distance_walked_since: 0.0 });
        let spot = stage.level.spot(cell);
        if self.body.is_stable && spot.is_next_to_an_edge && !self.habits.flies && !self.habits.crawls {
            self.reach_an_edge(stage);
            self.body.ends_its_travel = true;
        } else {
            self.meet_everyone(stage);
        }
        self.follow_the_platform(stage);
        self.stay_in_the_sky();
        self.jump_up_if_wanted(stage);
        self.jump_down_if_wanted(stage);
    }

    fn end_the_travel(&mut self) {
        self.body.ignores_friction = self.is_flying()
            || self.is_crawling()
            || !self.habits.flies && !self.habits.crawls && self.is_ready();
    }
}
