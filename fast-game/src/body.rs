use crate::clock::Clock;
use crate::geometry::{CELL_SIZE, Position, Velocity};
use crate::level::Level;

const RISING_GRAVITY: f64 = 1.0;
const FALLING_GRAVITY: f64 = 0.9;
const GROUND_FRICTION: f64 = 0.97;
const HORIZONTAL_AIR_FRICTION: f64 = 0.93;
const VERTICAL_AIR_FRICTION: f64 = 0.86;
const SLOWEST_SPEED: f64 = 0.2;
const HALF_BODY: f64 = CELL_SIZE / 2.0;
const LEFT_BORDER: f64 = 10.0;
const RIGHT_BORDER: f64 = 390.0;

/// What moves in a level, whoever it is.
#[derive(Clone, Copy, Debug)]
pub struct Body {
    pub position: Position,
    pub velocity: Velocity,
    pub fall_factor: f64,
    pub is_stable: bool,
}

impl Body {
    pub fn advance(&mut self, level: &Level, clock: Clock) {
        if self.velocity.y != 0.0 || !level.is_ground(self.position.cell_under_feet()) {
            self.is_stable = false;
        }
        if !self.is_stable {
            self.undergo_gravity(clock);
        }
        self.travel(level, clock);
        self.undergo_friction(clock);
    }

    fn undergo_gravity(&mut self, clock: Clock) {
        let gravity = if self.velocity.y < 0.0 { RISING_GRAVITY } else { self.fall_factor * FALLING_GRAVITY };
        self.velocity.y += gravity * clock.cycles_per_frame();
    }

    fn undergo_friction(&mut self, clock: Clock) {
        if self.is_stable {
            self.velocity.x *= clock.friction(GROUND_FRICTION);
        } else {
            self.velocity.x *= clock.friction(HORIZONTAL_AIR_FRICTION);
            self.velocity.y *= clock.friction(VERTICAL_AIR_FRICTION);
        }
        self.velocity.x = stop_if_slow(self.velocity.x);
        self.velocity.y = stop_if_slow(self.velocity.y);
    }

    fn travel(&mut self, level: &Level, clock: Clock) {
        let origin = self.position;
        self.position.x += self.velocity.x * clock.cycles_per_frame();
        self.position.y += self.velocity.y * clock.cycles_per_frame();
        if self.bumps_into_a_wall(origin, level) {
            self.position.x = origin.x;
            self.velocity.x = 0.0;
        }
        if self.velocity.y >= 0.0 && self.reaches_the_ground(origin, level) {
            self.land(level);
        }
    }

    fn bumps_into_a_wall(&self, origin: Position, level: &Level) -> bool {
        let is_leaving_the_screen = !(LEFT_BORDER..RIGHT_BORDER).contains(&self.position.x);
        let same_height = Position { y: origin.y, ..self.position };
        is_leaving_the_screen
            || self.pushes_against_a_wall(origin, level)
            || level.is_solid(same_height.cell())
    }

    fn pushes_against_a_wall(&self, origin: Position, level: &Level) -> bool {
        if self.velocity.x == 0.0 {
            return false;
        }
        let front = Position { x: origin.x + HALF_BODY.copysign(self.velocity.x), ..origin };
        level.is_solid(front.cell())
    }

    fn reaches_the_ground(&self, origin: Position, level: &Level) -> bool {
        !level.is_ground(origin.cell_under_feet()) && level.is_ground(self.position.cell_under_feet())
    }

    fn land(&mut self, level: &Level) {
        self.velocity.y = 0.0;
        self.is_stable = true;
        let mut cell = self.position.cell();
        while level.is_ground(cell) {
            cell = cell.above();
        }
        self.position.y = cell.standing_position().y;
    }
}

fn stop_if_slow(speed: f64) -> f64 {
    if speed.abs() <= SLOWEST_SPEED { 0.0 } else { speed }
}
