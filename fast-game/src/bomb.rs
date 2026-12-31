use crate::body::{Body, Traveller, advance};
use crate::enemy::Enemy;
use crate::geometry::{CELL_SIZE, Cell, Position, Size, Velocity};
use crate::keys::Direction;
use crate::particle::{Splinters, scatter};
use crate::stage::{Birth, Stage};

pub const BLAST_RADIUS: f64 = 60.0;
const BOUNCE: f64 = 0.5;
const LOWEST_BOUNCE: f64 = 2.0;
const KICK: Velocity = Velocity { x: 3.5, y: -7.4 };
const UPWARD_KICK: f64 = 18.0;
const LEAST_DRIFT: f64 = 1.5;
const SMALL_DRIFT: f64 = 0.5;
const CYCLES_BETWEEN_KICKS: f64 = 2.0;
/// Across and up: pears throw their bombs at 45 degrees.
const THROW: f64 = 10.0 * std::f64::consts::FRAC_1_SQRT_2;
const BLAST_RADIUS_OF_A_PEAR_BOMB: f64 = 80.0;
const POWER_OF_A_PEAR_BOMB: f64 = 30.0;
const EXTRA_SPEED_OF_KICKED_PEAR_BOMBS: f64 = 3.0;
const EXTRA_FUSE_OF_KICKED_PEAR_BOMBS: f64 = 16.0;
const SIZE_OF_A_GREEN_BOMB: Size = Size { width: 22.1, height: 21.0 };

/// Igor has classic bombs when he enters a level. The coloured rays give him other ones.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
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
}

/// Whose bomb it is decides whom it hurts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Explosive {
    OfIgor(BombKind),
    OfAPear,
}

impl BombKind {
    fn fuse(self) -> f64 {
        match self {
            BombKind::Classic | BombKind::Blue => 45.0,
            BombKind::Black => 100.0,
            BombKind::Green => 200.0,
        }
    }

    /// How long the picture of the blast stays: measured in the real game.
    fn cycles_of_the_blast(self) -> f64 {
        match self {
            BombKind::Classic => 16.5,
            BombKind::Black => 18.8,
            BombKind::Blue => 30.8,
            BombKind::Green => 17.2,
        }
    }

    fn power(self) -> f64 {
        match self {
            BombKind::Classic => 30.0,
            BombKind::Black | BombKind::Blue => 20.0,
            BombKind::Green => 25.0,
        }
    }

    /// For how many cycles, and how strongly, the blast shakes the screen.
    fn shaking(self) -> Option<(f64, f64)> {
        match self {
            BombKind::Classic => Some((11.2, 1.5)),
            BombKind::Black => Some((10.0, 4.0)),
            BombKind::Blue | BombKind::Green => None,
        }
    }

    fn scatters_ice(self) -> bool {
        matches!(self, BombKind::Classic | BombKind::Green)
    }
}

impl Explosive {
    fn fuse(self) -> f64 {
        match self {
            Explosive::OfIgor(kind) => kind.fuse(),
            Explosive::OfAPear => 45.0,
        }
    }

    fn cycles_of_the_blast(self) -> f64 {
        match self {
            Explosive::OfIgor(kind) => kind.cycles_of_the_blast(),
            Explosive::OfAPear => 0.5,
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
    bounces: bool,
    /// Igor kicks a flying bomb only once.
    can_be_kicked_in_the_air: bool,
    bounce_to_come: Option<Velocity>,
    cycles_since_kick: f64,
    is_gone: bool,
}

impl Bomb {
    pub fn dropped_by_igor(position: Position, kind: BombKind, birth: Birth) -> Bomb {
        Bomb::appearing_at(position, Explosive::OfIgor(kind), birth)
    }

    pub fn thrown_from(position: Position, facing: Direction, explosive: Explosive, birth: Birth) -> Bomb {
        let mut bomb = Bomb::appearing_at(position, explosive, birth);
        bomb.body.velocity = Velocity { x: facing.sign() * THROW, y: -THROW };
        bomb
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
            bounces: false,
            can_be_kicked_in_the_air: true,
            bounce_to_come: None,
            cycles_since_kick: f64::INFINITY,
            is_gone: false,
        }
    }

    pub fn is_from_igor(&self) -> bool {
        matches!(self.explosive, Explosive::OfIgor(_))
    }

    pub fn position(&self) -> Position {
        self.body.position
    }

    pub fn is_exploding(&self) -> bool {
        self.fuse_left <= 0.0
    }

    pub fn kick(&mut self, direction: Direction, climbs_a_step: bool) {
        if !self.can_be_kicked() {
            return;
        }
        if climbs_a_step {
            self.body.position.y -= CELL_SIZE / 2.0 + 1.0;
        }
        self.body.velocity = Velocity { x: direction.sign() * KICK.x, y: KICK.y };
        self.receive_a_kick();
    }

    pub fn kick_upwards(&mut self, direction: Direction) {
        if !self.can_be_kicked() {
            return;
        }
        let mut drift = self.body.velocity.x * 2.0;
        if drift.abs() <= LEAST_DRIFT {
            drift = direction.sign() * SMALL_DRIFT;
        }
        self.body.velocity = Velocity { x: drift, y: -UPWARD_KICK };
        self.receive_a_kick();
        self.body.is_stable = false;
    }

    fn can_be_kicked(&self) -> bool {
        let was_just_kicked = self.cycles_since_kick <= CYCLES_BETWEEN_KICKS;
        !was_just_kicked && !self.is_exploding() && (self.can_be_kicked_in_the_air || self.body.is_stable)
    }

    fn receive_a_kick(&mut self) {
        if self.is_from_igor() {
            self.can_be_kicked_in_the_air &= self.body.is_stable;
        } else {
            self.body.velocity.x *= EXTRA_SPEED_OF_KICKED_PEAR_BOMBS;
            self.fuse_left += EXTRA_FUSE_OF_KICKED_PEAR_BOMBS;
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
        self.is_gone = self.body.is_below_the_screen();
        self.body.stay_inside_the_borders();
    }

    fn explode(&mut self, stage: &mut Stage) {
        self.fuse_left = 0.0;
        match self.explosive {
            Explosive::OfIgor(kind) => self.hit_enemies(kind, stage),
            Explosive::OfAPear => self.hit_igor(stage),
        }
    }

    fn hit_igor(&self, stage: &mut Stage) {
        let igor = &mut stage.igor;
        if igor.body.position.distance_to(self.body.position) <= BLAST_RADIUS_OF_A_PEAR_BOMB {
            igor.die();
            igor.body.undergo_a_blast(self.body.position, BLAST_RADIUS_OF_A_PEAR_BOMB, POWER_OF_A_PEAR_BOMB);
        }
    }

    fn hit_enemies(&self, kind: BombKind, stage: &mut Stage) {
        if let Some((cycles, power)) = kind.shaking() {
            stage.shaking.start(cycles, power);
        }
        let is_of_use = stage.enemies.iter().any(|enemy| !enemy.is_dying() && self.reaches(enemy));
        stage.bombs_for_nothing += usize::from(!is_of_use);
        for index in 0..stage.enemies.len() {
            let mut enemy = stage.enemies[index];
            if self.reaches(&enemy) {
                self.hit(&mut enemy, kind, stage);
                stage.enemies[index] = enemy;
            }
        }
        stage.breaks_an_unknown_rule |= stage.level.has_a_secret_to_blow_up(self.body.position, BLAST_RADIUS);
        if kind.scatters_ice() {
            let count = stage.dice.roll(2) as usize + 2;
            scatter(Splinters::Bomb, self.body.position, count, stage);
        }
    }

    fn hit(&self, enemy: &mut Enemy, kind: BombKind, stage: &mut Stage) {
        match kind {
            BombKind::Classic | BombKind::Green => enemy.freeze(stage),
            BombKind::Black => enemy.die_in_a_blast(stage),
            BombKind::Blue => enemy.knock_with_a_blast(),
        }
        enemy.body.undergo_a_blast(self.body.position, BLAST_RADIUS, kind.power());
        match kind {
            BombKind::Classic | BombKind::Green => {}
            BombKind::Black => enemy.leap_out_of_the_blast(&mut stage.dice),
            BombKind::Blue => enemy.drop_through_the_platform(),
        }
    }

    fn explodes_at_the_slightest_touch(&self) -> bool {
        self.explosive == Explosive::OfIgor(BombKind::Green) && !self.is_exploding()
    }

    fn occupies(&self, cell: Cell) -> bool {
        let center = self.body.position.cell();
        cell.is_on_the_screen() && [center, center.left(), center.right(), center.above()].contains(&cell)
    }

    fn touches(&self, enemy: &Enemy) -> bool {
        let position = self.body.position;
        !enemy.is_dying() && !enemy.is_gone && enemy.overlaps(position, SIZE_OF_A_GREEN_BOMB)
    }

    /// A bomb on the ground spares those who are under its platform.
    fn reaches(&self, enemy: &Enemy) -> bool {
        let position = enemy.body.position;
        let is_under_the_platform = self.body.is_stable && position.y > self.body.position.y + CELL_SIZE;
        !enemy.is_gone && !is_under_the_platform && position.distance_to(self.body.position) <= BLAST_RADIUS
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

    fn enter_a_cell(&mut self, stage: &mut Stage) {
        let cell = self.body.position.cell();
        let touches = |enemy: &Enemy| enemy.occupies(cell) && self.touches(enemy);
        if self.explodes_at_the_slightest_touch() && stage.enemies.iter().any(touches) {
            self.explode(stage);
        }
        self.body.go_through_teleporters(stage);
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
        if bomb.explodes_at_the_slightest_touch() && is_met {
            bomb.explode(stage);
            stage.bombs[index] = bomb;
        }
    }
}

pub fn update(index: usize, stage: &mut Stage) {
    let mut bomb = stage.bombs[index];
    bomb.update(stage);
    stage.bombs[index] = bomb;
}

pub fn clean_up(bombs: &mut Vec<Bomb>) {
    bombs.retain(|bomb| !bomb.is_gone);
}
