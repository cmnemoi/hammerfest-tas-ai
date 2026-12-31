mod habits;
mod look;
mod moves;

use crate::body::{Body, Traveller, advance};
use crate::bomb;
use crate::dice::Dice;
use crate::geometry::{CELL_SIZE, Cell, Position, Size, Velocity};
use crate::igor::Igor;
use crate::keys::Direction;
use crate::level::{EnemyKind, EnemySpawn, Tile};
use crate::particle::{Splinters, raise_dust, scatter};
use crate::saw;
use crate::shot;
use crate::spear::Spear;
use crate::stage::Stage;
use habits::{Habits, Shooting};
use look::{Gesture, Look};

const WALKING_SPEED: f64 = 2.0;
const EXTRA_SPEED_PER_ANGER: f64 = 0.7;
const MOST_ANGER: u32 = 3;
const CLOSE_TO_IGOR: f64 = 110.0;
pub const DEADLY_REACH: f64 = 20.0;
const FREEZE: f64 = 160.0;
const KNOCK_OF_A_BLAST: f64 = KNOCK * 0.75;
const DRIFT_LEFT_BY_A_BLUE_BOMB: f64 = 0.3;
const LEAP_BEFORE_THE_DROP: f64 = 6.0;
const MOST_EXTRA_LEAP: i32 = 20;
const KNOCK: f64 = 120.0;
const FALL_FACTOR_OF_ICE: f64 = 2.3;
const FALL_FACTOR_WHEN_KNOCKED: f64 = 1.5;
const FALL_FACTOR_OF_THE_DEAD: f64 = 1.75;
const LEAP_OF_THE_DEAD: f64 = 10.0;
const HIGHEST_LEAP_OF_A_KNOCKED_LITCHI: f64 = 11.4;
pub const DEADLY_SPEED: f64 = 4.0;
const KNOCKING_SPEED: f64 = 2.0;
const DUSTY_FALL: f64 = 80.0;
const SPEED_THAT_CRACKS_ICE: f64 = 4.0;
const CYCLES_BETWEEN_CRACKS: f64 = 10.0;
const CRACK_SHAKING: (f64, f64) = (6.4, 2.0);
const DEATH_SHAKING: (f64, f64) = (10.0, 3.0);
const SPEED_THAT_LEAVES_A_TRAIL: f64 = 2.0;
const ROLLS_PER_TRAIL_SPARK: usize = 5;
const CYCLES_BEFORE_SHOOTING: f64 = 96.0;
const CYCLES_BEFORE_THROWING_A_BALL_AGAIN: f64 = 48.0;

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
}

#[derive(Clone, Copy, Debug)]
pub struct Enemy {
    number: usize,
    kind: EnemyKind,
    habits: Habits,
    look: Look,
    pub body: Body,
    facing: Direction,
    pub condition: Condition,
    plan: Option<Plan>,
    anger: u32,
    has_looked_for_igor: bool,
    is_near_igor: bool,
    cycles_before_shooting: f64,
    /// A strawberry throws its ball, and waits for it to come back.
    has_a_ball: bool,
    cycles_before_throwing: f64,
    cycles_before_next_crack: f64,
    /// After a blue bomb, the enemy falls through platforms down to this height.
    lands_only_below: Option<f64>,
    pub is_gone: bool,
}

/// Things touch each other when one of them enters a cell that the other occupies.
pub fn meet_igor(igor: &mut Igor, stage: &Stage) {
    let cell = igor.body.position.cell();
    if stage.enemies.iter().any(|enemy| enemy.occupies(cell) && enemy.is_deadly_at(igor.body.position))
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
        let facing = if dice.roll_a_side() < 0.0 { Direction::Left } else { Direction::Right };
        Enemy {
            number,
            kind: spawn.kind,
            habits: Habits::of(spawn.kind),
            look: Look::of(spawn.kind, anger > 0),
            body: Body::at(spawn.cell.standing_position().lowered(-1.0)),
            facing,
            condition: Condition::Healthy,
            plan: None,
            anger,
            has_looked_for_igor: false,
            is_near_igor: false,
            cycles_before_shooting: CYCLES_BEFORE_SHOOTING,
            has_a_ball: spawn.kind == EnemyKind::Strawberry,
            cycles_before_throwing: CYCLES_BEFORE_THROWING_A_BALL_AGAIN,
            cycles_before_next_crack: 0.0,
            lands_only_below: None,
            is_gone: false,
        }
    }

    /// Called before anyone moves.
    pub fn start_a_frame(&mut self) {
        self.look.start_a_frame();
    }

    pub fn is_dying(&self) -> bool {
        self.condition == Condition::Dying
    }

    /// Bombs break the shell of a litchi instead of freezing or killing it.
    fn has_a_shell(&self) -> bool {
        self.kind == EnemyKind::Litchi
    }

    /// Whoever is knocked is not knocked any more once frozen.
    pub fn freeze(&mut self, stage: &mut Stage) {
        if self.is_dying() {
            return;
        }
        // The rules of a litchi without its shell have not been written yet.
        stage.breaks_an_unknown_rule |= self.has_a_shell();
        self.condition = Condition::Frozen { left: FREEZE };
        self.body.fall_factor = FALL_FACTOR_OF_ICE;
        self.body.slides = true;
        self.body.bumps_into_platform_sides = true;
        self.body.ignores_next_platform = false;
        self.plan = None;
        self.look.change_to(Gesture::Frozen);
    }

    pub fn update(&mut self, stage: &mut Stage) {
        let cycles = stage.clock.cycles_per_frame();
        self.cycles_before_next_crack -= cycles;
        self.shoot_if_wanted(cycles, stage);
        self.look_for_igor(stage);
        self.recover(cycles);
        self.follow_the_plan(cycles, stage);
        self.look.animate(cycles);
        advance(self, stage);
        if self.has_a_shell() && self.is_stunned() {
            self.body.velocity.y = self.body.velocity.y.max(-HIGHEST_LEAP_OF_A_KNOCKED_LITCHI);
        }
        if self.body.is_below_the_screen() {
            let (cycles, power) = DEATH_SHAKING;
            stage.shaking.start(cycles, power);
            self.condition = Condition::Dying;
            self.is_gone = true;
        }
        self.body.stay_inside_the_borders();
        if self.lands_only_below.is_some_and(|height| self.body.position.y >= height) && !self.is_dying() {
            self.body.lands_on_platforms = true;
            self.lands_only_below = None;
        }
        self.leave_a_trail(stage);
        self.face_the_way();
        self.look_like_falling();
        self.cycles_before_throwing -= cycles;
    }

    fn look_like_falling(&mut self) {
        if self.is_healthy() && !self.body.is_stable && self.look.gesture() == Gesture::Walking {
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
            self.is_healthy() && self.body.position.distance_to(stage.igor.body.position) <= sight;
    }

    fn recover(&mut self, cycles: f64) {
        match self.condition {
            Condition::Frozen { left } if left <= cycles => self.melt(),
            Condition::Frozen { left } => self.condition = Condition::Frozen { left: left - cycles },
            Condition::Knocked { left } if left <= cycles => self.wake_up(),
            Condition::Knocked { left } => self.condition = Condition::Knocked { left: left - cycles },
            Condition::Healthy | Condition::Dying => {}
        }
    }

    fn melt(&mut self) {
        self.anger = (self.anger + 1).min(MOST_ANGER);
        self.look.get_angry();
        self.body.slides = false;
        self.wake_up();
    }

    fn wake_up(&mut self) {
        self.condition = Condition::Healthy;
        self.body.fall_factor = 1.0;
        self.body.bumps_into_platform_sides = false;
        self.plan = None;
        self.walk();
        if !self.body.is_stable {
            self.look.change_to(Gesture::InTheAir);
        }
    }

    fn follow_the_plan(&mut self, cycles: f64, stage: &mut Stage) {
        let Some(plan) = &mut self.plan else { return };
        let (Plan::Move { delay, .. } | Plan::Shoot { delay, .. } | Plan::WalkAgain { delay }) = plan;
        *delay -= cycles;
        if *delay > 0.0 {
            return;
        }
        match self.plan.take() {
            Some(Plan::Move { velocity, .. }) => self.start_moving(velocity),
            Some(Plan::Shoot { shooting, .. }) => {
                self.plan = Some(Plan::WalkAgain { delay: shooting.rest });
                self.halt();
                self.look.change_to(Gesture::Shooting);
                self.has_a_ball = false;
                shot::fire(shooting.kind, self.body.position, self.facing, stage);
            }
            Some(Plan::WalkAgain { .. }) if self.is_ready() => self.start_moving(self.walking_velocity()),
            Some(Plan::WalkAgain { .. }) | None => {}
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
        if can_shoot && stage.dice.roll(1000) < shooting.chance && self.finds_something_to_shoot(stage) {
            self.plan = Some(Plan::Shoot { shooting, delay: shooting.aiming });
            self.halt();
            self.look.change_to(Gesture::TakingAim);
        }
    }

    fn finds_something_to_shoot(&self, stage: &mut Stage) -> bool {
        if self.kind != EnemyKind::Strawberry {
            return true;
        }
        if !self.has_a_ball || self.cycles_before_throwing > 0.0 {
            return false;
        }
        let _only_strawberry = stage.dice.roll(1);
        stage.choose_igor();
        true
    }

    pub fn catch_the_ball(&mut self) {
        self.has_a_ball = true;
        self.cycles_before_throwing = CYCLES_BEFORE_THROWING_A_BALL_AGAIN;
    }

    pub fn is_the_strawberry(&self) -> bool {
        self.kind == EnemyKind::Strawberry && !self.is_gone
    }

    fn walk(&mut self) {
        if self.is_ready() {
            self.plan = Some(Plan::Move { velocity: self.walking_velocity(), delay: 0.0 });
            self.look.change_to(Gesture::Walking);
        }
    }

    fn walking_velocity(&self) -> Velocity {
        let speed = WALKING_SPEED * self.habits.speed * (1.0 + EXTRA_SPEED_PER_ANGER * f64::from(self.anger));
        Velocity { x: self.facing.sign() * speed, y: 0.0 }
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
        if self.is_stunned() {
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
        self.is_healthy() && self.body.is_stable && self.plan.is_none()
    }

    fn is_healthy(&self) -> bool {
        self.condition == Condition::Healthy
    }

    fn is_frozen(&self) -> bool {
        matches!(self.condition, Condition::Frozen { .. })
    }

    fn is_stunned(&self) -> bool {
        matches!(self.condition, Condition::Frozen { .. } | Condition::Knocked { .. })
    }

    pub fn overlaps(&self, position: Position, size: Size) -> bool {
        self.body.position.overlaps(self.look.size(), position, size)
    }

    /// Enemies occupy one more cell than the others, under their feet.
    pub fn occupies(&self, cell: Cell) -> bool {
        let feet = self.body.position.cell();
        !self.is_gone
            && cell.is_on_the_screen()
            && [feet, feet.left(), feet.right(), feet.above(), feet.below()].contains(&cell)
    }

    fn is_deadly_at(&self, position: Position) -> bool {
        self.is_healthy() && self.body.position.distance_to(position) <= DEADLY_REACH
    }

    fn meet_the_spears(&mut self, stage: &mut Stage) {
        let cell = self.body.position.cell();
        let touches =
            |spear: &Spear| spear.occupies(cell) && spear.overlaps(self.body.position, self.look.size());
        if self.is_dying() || !stage.level.spears().iter().any(touches) {
            return;
        }
        if self.has_a_shell() {
            self.take_a_deadly_hit(0.0);
        } else {
            self.shatter(stage);
            let drift = f64::from(stage.dice.roll(200)) / 10.0 * stage.dice.roll_a_side();
            self.die(drift);
        }
    }

    fn meet_other_enemies(&mut self, stage: &mut Stage) {
        let cell = self.body.position.cell();
        let own_number = self.number;
        for other in stage.enemies.iter_mut().filter(|other| other.number != own_number) {
            let is_touching = other.occupies(cell)
                && !other.is_dying()
                && !self.is_dying()
                && self.overlaps(other.body.position, other.look.size());
            if is_touching {
                self.strike(other);
                other.strike(self);
            }
        }
    }

    /// A block of ice kills or knocks what it runs into.
    fn strike(&self, other: &mut Enemy) {
        if !self.is_frozen() || other.is_frozen() {
            return;
        }
        let Velocity { x, y } = self.body.velocity;
        let speed = x.hypot(y);
        if speed >= DEADLY_SPEED {
            other.take_a_deadly_hit(x);
        } else if speed >= KNOCKING_SPEED {
            other.knock(KNOCK);
        }
    }

    /// Whether it is a block of ice fast enough to hurt what it runs into.
    pub fn strikes(&self) -> bool {
        self.is_frozen() && self.body.velocity.x.hypot(self.body.velocity.y) >= KNOCKING_SPEED
    }

    pub fn size(&self) -> Size {
        self.look.size()
    }

    pub fn die_in_a_blast(&mut self, stage: &mut Stage) {
        self.shatter(stage);
        if !self.is_dying() {
            self.take_a_deadly_hit(0.0);
        }
    }

    /// What kills the others only knocks a litchi.
    fn take_a_deadly_hit(&mut self, drift: f64) {
        if !self.has_a_shell() {
            self.die(drift);
        } else if !self.is_stunned() {
            self.knock(KNOCK);
        }
    }

    /// The ice around a frozen enemy that dies flies into pieces.
    fn shatter(&self, stage: &mut Stage) {
        if self.is_frozen() {
            let count = stage.dice.roll(3) as usize + 2;
            scatter(Splinters::OfABomb, self.body.position, count, stage);
        }
    }

    pub fn leap_out_of_the_blast(&mut self, dice: &mut Dice) {
        self.body.velocity.y = -LEAP_OF_THE_DEAD - f64::from(dice.roll(MOST_EXTRA_LEAP));
    }

    pub fn knock_with_a_blast(&mut self) {
        if self.is_dying() {
            return;
        }
        if self.is_frozen() {
            self.melt();
        }
        self.knock(KNOCK_OF_A_BLAST);
    }

    pub fn drop_through_the_platform(&mut self) {
        self.body.velocity.x *= DRIFT_LEFT_BY_A_BLUE_BOMB;
        self.body.velocity.y = -LEAP_BEFORE_THE_DROP;
        if !self.is_dying() {
            self.body.lands_on_platforms = false;
            self.lands_only_below = Some(self.body.position.y + CELL_SIZE * 1.5);
        }
    }

    fn die(&mut self, drift: f64) {
        self.condition = Condition::Dying;
        self.body.velocity = Velocity { x: drift, y: -LEAP_OF_THE_DEAD };
        self.body.has_substance = false;
        self.body.fall_factor = FALL_FACTOR_OF_THE_DEAD;
        self.plan = None;
    }

    fn knock(&mut self, cycles: f64) {
        self.condition = Condition::Knocked { left: cycles };
        self.body.fall_factor = FALL_FACTOR_WHEN_KNOCKED;
        self.body.bumps_into_platform_sides = true;
        self.body.ignores_next_platform = false;
        self.plan = None;
        self.look.change_to(Gesture::Knocked);
    }

    fn crack(&mut self, stage: &mut Stage) {
        if !self.is_frozen() || self.body.velocity.x.abs() < SPEED_THAT_CRACKS_ICE {
            return;
        }
        if self.cycles_before_next_crack <= 0.0 {
            let (cycles, power) = CRACK_SHAKING;
            stage.shaking.start(cycles, power);
            let count = stage.dice.roll(4) as usize + 1;
            scatter(Splinters::OfAnEnemy, self.body.position, count, stage);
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
        self.climb_if_possible(stage);
        let is_inside_a_wall = stage.level.tile_at(self.body.position.cell()) == Tile::Wall;
        let can_turn_back = !self.is_healthy() || self.body.is_stable;
        if !self.body.ends_its_travel && !is_inside_a_wall && can_turn_back {
            self.turn_back();
        }
        self.crack(stage);
    }

    fn land(&mut self, fallen_height: f64, stage: &mut Stage) {
        self.body.settle_on_the_ground(stage);
        if self.is_frozen() {
            let count = stage.dice.roll(3) as usize + 2;
            scatter(Splinters::OfAnEnemy, self.body.position, count, stage);
            if fallen_height >= DUSTY_FALL {
                raise_dust(&mut stage.dice);
            }
        }
        self.halt();
        self.walk();
    }

    fn enter_a_cell(&mut self, stage: &mut Stage) {
        let spot = stage.level.spot(self.body.position.cell());
        if self.body.is_stable && spot.is_next_to_an_edge {
            self.reach_an_edge(stage);
            self.body.ends_its_travel = true;
        } else {
            let igor = stage.igor.body.position;
            if stage.igor.occupies(self.body.position.cell()) && self.is_deadly_at(igor) {
                stage.igor.die();
            }
            self.meet_the_spears(stage);
            saw::meet_enemy(self, stage);
            self.meet_other_enemies(stage);
            stage.enemies[self.number] = *self;
            bomb::meet_enemy(self.number, stage);
            *self = stage.enemies[self.number];
        }
        self.jump_up_if_wanted(stage);
        self.jump_down_if_wanted(stage);
    }

    fn end_the_travel(&mut self) {
        self.body.ignores_friction = self.is_ready();
    }
}
