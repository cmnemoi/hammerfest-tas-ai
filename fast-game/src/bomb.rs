use crate::body::{Body, Traveller, advance};
use crate::enemy;
use crate::geometry::{CELL_SIZE, Position, Velocity};
use crate::keys::Direction;
use crate::particle::{Splinters, scatter};
use crate::stage::Stage;

const FUSE: f64 = 45.0;
const BLAST_ANIMATION: f64 = 16.5;
const BLAST_RADIUS: f64 = 60.0;
const BLAST_POWER: f64 = 30.0;
const BLAST_SHAKING: (f64, f64) = (11.2, 1.5);
const BOUNCE: f64 = 0.5;
const LOWEST_BOUNCE: f64 = 2.0;
const KICK: Velocity = Velocity { x: 3.5, y: -7.4 };
const UPWARD_KICK: f64 = 18.0;
const LEAST_DRIFT: f64 = 1.5;
const SMALL_DRIFT: f64 = 0.5;
const CYCLES_BETWEEN_KICKS: f64 = 2.0;

#[derive(Clone, Copy, Debug)]
pub struct Bomb {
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
    pub fn dropped_at(position: Position) -> Bomb {
        let body =
            Body { slides: false, bumps_into_platform_sides: true, ..Body::at(position.lowered(-1.0)) };
        Bomb {
            body,
            fuse_left: FUSE,
            blast_left: BLAST_ANIMATION,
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

    fn explode(&self, stage: &mut Stage) {
        let (cycles, power) = BLAST_SHAKING;
        stage.shaking.start(cycles, power);
        for enemy in &mut stage.enemies {
            if self.reaches(enemy) {
                enemy.freeze();
                enemy.body.undergo_a_blast(self.body.position, BLAST_RADIUS, BLAST_POWER);
            }
        }
        stage.breaks_an_unknown_rule |= stage.level.has_a_secret_to_blow_up(self.body.position, BLAST_RADIUS);
        let count = stage.dice.roll(2) as usize + 2;
        scatter(Splinters::OfABomb, self.body.position, count, stage);
    }

    /// A bomb on the ground spares those who are under its platform.
    fn reaches(&self, enemy: &enemy::Enemy) -> bool {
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
    }

    fn enter_a_cell(&mut self, stage: &mut Stage) {
        self.body.go_through_teleporters(stage);
    }
}

/// Lets time pass for the kicks, before Igor acts.
pub fn forget_old_kicks(bombs: &mut [Bomb], cycles: f64) {
    for bomb in bombs {
        bomb.cycles_since_kick += cycles;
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
