use crate::body::{Body, Traveller, advance};
use crate::enemy::Enemy;
use crate::geometry::{CELL_SIZE, Cell, Position, Size, Velocity};
use crate::keys::Direction;
use crate::particle::{Splinters, scatter};
use crate::saw;
use crate::stage::Stage;

pub const BLAST_RADIUS: f64 = 60.0;
const BOUNCE: f64 = 0.5;
const LOWEST_BOUNCE: f64 = 2.0;
const KICK: Velocity = Velocity { x: 3.5, y: -7.4 };
const UPWARD_KICK: f64 = 18.0;
const LEAST_DRIFT: f64 = 1.5;
const SMALL_DRIFT: f64 = 0.5;
const CYCLES_BETWEEN_KICKS: f64 = 2.0;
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

#[derive(Clone, Copy, Debug)]
pub struct Bomb {
    kind: BombKind,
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
    pub fn dropped_at(position: Position, kind: BombKind) -> Bomb {
        let body =
            Body { slides: false, bumps_into_platform_sides: true, ..Body::at(position.lowered(-1.0)) };
        Bomb {
            kind,
            body,
            fuse_left: kind.fuse(),
            blast_left: kind.cycles_of_the_blast(),
            bounces: false,
            can_be_kicked_in_the_air: true,
            bounce_to_come: None,
            cycles_since_kick: f64::INFINITY,
            is_gone: false,
        }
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
        if !self.body.is_stable {
            self.can_be_kicked_in_the_air = false;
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
        if let Some((cycles, power)) = self.kind.shaking() {
            stage.shaking.start(cycles, power);
        }
        let is_of_use = stage.enemies.iter().any(|enemy| !enemy.is_dying() && self.reaches(enemy));
        stage.bombs_for_nothing += usize::from(!is_of_use);
        for index in 0..stage.enemies.len() {
            let mut enemy = stage.enemies[index];
            if self.reaches(&enemy) {
                self.hit(&mut enemy, stage);
                stage.enemies[index] = enemy;
            }
        }
        saw::stun_those(|position| self.blows(position), stage);
        stage.breaks_an_unknown_rule |= stage.level.has_a_secret_to_blow_up(self.body.position, BLAST_RADIUS);
        if self.kind.scatters_ice() {
            let count = stage.dice.roll(2) as usize + 2;
            scatter(Splinters::OfABomb, self.body.position, count, stage);
        }
    }

    fn hit(&self, enemy: &mut Enemy, stage: &mut Stage) {
        match self.kind {
            BombKind::Classic | BombKind::Green => enemy.freeze(stage),
            BombKind::Black => enemy.die_in_a_blast(stage),
            BombKind::Blue => enemy.knock_with_a_blast(),
        }
        enemy.body.undergo_a_blast(self.body.position, BLAST_RADIUS, self.kind.power());
        match self.kind {
            BombKind::Classic | BombKind::Green => {}
            BombKind::Black => enemy.leap_out_of_the_blast(&mut stage.dice),
            BombKind::Blue => enemy.drop_through_the_platform(),
        }
    }

    fn explodes_at_the_slightest_touch(&self) -> bool {
        self.kind == BombKind::Green && !self.is_exploding()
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
    fn blows(&self, position: Position) -> bool {
        let is_under_the_platform = self.body.is_stable && position.y > self.body.position.y + CELL_SIZE;
        !is_under_the_platform && position.distance_to(self.body.position) <= BLAST_RADIUS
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

    fn enter_a_cell(&mut self, stage: &mut Stage) {
        let cell = self.body.position.cell();
        let touches = |enemy: &Enemy| enemy.occupies(cell) && self.touches(enemy);
        if self.explodes_at_the_slightest_touch() && stage.enemies.iter().any(touches) {
            self.explode(stage);
        }
        stage.breaks_an_unknown_rule |= saw::may_be_disturbed_from(self.body.position, stage);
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

pub fn update_all(stage: &mut Stage) {
    for index in 0..stage.bombs.len() {
        let mut bomb = stage.bombs[index];
        bomb.update(stage);
        stage.bombs[index] = bomb;
    }
}

pub fn clean_up(bombs: &mut Vec<Bomb>) {
    bombs.retain(|bomb| !bomb.is_gone);
}
