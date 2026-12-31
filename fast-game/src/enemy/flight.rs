//! Whales fly at 45 degrees and bounce on everything, until they are frozen, knocked or killed.

use super::{Enemy, Gesture};
use crate::geometry::{CELL_SIZE, ROWS, Velocity};
use crate::keys::Direction;

const TOP_OF_THE_SKY: f64 = CELL_SIZE;
const BOTTOM_OF_THE_SKY: f64 = ROWS as f64 * CELL_SIZE;

impl Enemy {
    pub(super) fn is_flying(&self) -> bool {
        self.body.floats
    }

    pub(super) fn take_off(&mut self) {
        self.body.floats = true;
        self.body.ignores_friction = true;
        self.body.is_caught_in_flight = false;
        self.fly(Vertical::Up);
        self.look.change_to(Gesture::Walking);
    }

    pub(super) fn stop_flying(&mut self) {
        self.body.floats = false;
        self.body.ignores_friction = false;
    }

    pub(super) fn fly(&mut self, vertical: Vertical) {
        let speed = self.speed() * std::f64::consts::FRAC_1_SQRT_2;
        let rise = match vertical {
            Vertical::Up => -speed,
            Vertical::Down => speed,
        };
        self.body.velocity = Velocity { x: self.facing.sign() * speed, y: rise };
    }

    pub(super) fn bounce_on_a_wall(&mut self, facing: Direction) {
        self.facing = facing;
        self.fly(self.vertical());
        self.body.ends_its_travel = true;
    }

    pub(super) fn bounce_towards(&mut self, vertical: Vertical) {
        self.fly(vertical);
        self.body.ends_its_travel = true;
    }

    pub(super) fn stay_in_the_sky(&mut self) {
        if self.is_flying() && self.body.position.y >= BOTTOM_OF_THE_SKY {
            self.body.position.y = BOTTOM_OF_THE_SKY;
            self.fly(Vertical::Up);
        }
    }

    /// Its anger may have changed since its last bounce, and nothing bounds the top of the sky.
    pub(super) fn keep_flying(&mut self) {
        if !self.is_flying() {
            return;
        }
        let is_at_the_top = self.body.position.y <= TOP_OF_THE_SKY;
        self.fly(if is_at_the_top { Vertical::Down } else { self.vertical() });
    }

    fn vertical(&self) -> Vertical {
        if self.body.velocity.y < 0.0 { Vertical::Up } else { Vertical::Down }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Vertical {
    Up,
    Down,
}
