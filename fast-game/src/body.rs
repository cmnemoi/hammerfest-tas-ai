use crate::clock::Clock;
use crate::geometry::{CELL_SIZE, Cell, Position, Velocity};
use crate::level::Level;

const RISING_GRAVITY: f64 = 1.0;
const FALLING_GRAVITY: f64 = 0.9;
const GROUND_FRICTION: f64 = 0.97;
const HORIZONTAL_AIR_FRICTION: f64 = 0.93;
const VERTICAL_AIR_FRICTION: f64 = 0.86;
const SLOWEST_SPEED: f64 = 0.2;
/// Fast moves are cut into strides, so that nobody jumps over a platform.
const LONGEST_STRIDE: f64 = CELL_SIZE;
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

#[derive(Clone, Copy)]
struct Stride {
    x: f64,
    y: f64,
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
        let width = self.velocity.x * clock.cycles_per_frame();
        let height = self.velocity.y * clock.cycles_per_frame();
        let strides = (width.abs().max(height.abs()) / LONGEST_STRIDE).ceil();
        let mut stride = Stride { x: width / strides, y: height / strides };
        for _ in 0..strides as u32 {
            self.make(&mut stride, level);
        }
    }

    fn make(&mut self, stride: &mut Stride, level: &Level) {
        let origin = self.position;
        self.position.x += stride.x;
        self.position.y += stride.y;
        if self.bumps_into_a_wall(origin, *stride, level) {
            self.position.x = origin.x;
            self.stop_at_wall(stride);
        }
        if stride.y >= 0.0 && self.reaches_the_ground(origin, level) {
            self.land(stride, level);
        }
        self.avoid_entering_a_platform(origin.cell(), stride, level);
    }

    fn bumps_into_a_wall(&self, origin: Position, stride: Stride, level: &Level) -> bool {
        let is_leaving_the_screen = !(LEFT_BORDER..RIGHT_BORDER).contains(&self.position.x);
        let same_height = Position { y: origin.y, ..self.position };
        is_leaving_the_screen
            || self.pushes_against_a_wall(origin, level)
            || level.is_solid(same_height.cell())
            || (stride.y > 0.0 && self.falls_on_a_wall(origin, level))
    }

    fn pushes_against_a_wall(&self, origin: Position, level: &Level) -> bool {
        if self.velocity.x == 0.0 {
            return false;
        }
        let front = Position { x: origin.x + HALF_BODY.copysign(self.velocity.x), ..origin };
        level.is_solid(front.cell())
    }

    fn falls_on_a_wall(&self, origin: Position, level: &Level) -> bool {
        !level.is_wall(origin.cell_under_feet()) && level.is_wall(self.position.cell_under_feet())
    }

    fn reaches_the_ground(&self, origin: Position, level: &Level) -> bool {
        !level.is_ground(origin.cell_under_feet()) && level.is_ground(self.position.cell_under_feet())
    }

    /// Diagonal moves can enter a platform by its corner.
    fn avoid_entering_a_platform(&mut self, origin: Cell, stride: &mut Stride, level: &Level) {
        let entered = self.position.cell();
        if level.is_solid(origin) || self.velocity.y < 0.0 {
            return;
        }
        if entered.row > origin.row && self.velocity.y > 0.0 && level.is_platform(entered) {
            self.position = origin.standing_position();
            self.land(stride, level);
        } else if entered.row != origin.row && entered.column != origin.column && level.is_ground(entered) {
            self.position = origin.standing_position();
            self.stop_at_wall(stride);
        }
    }

    fn stop_at_wall(&mut self, stride: &mut Stride) {
        stride.x = 0.0;
        self.velocity.x = 0.0;
    }

    fn land(&mut self, stride: &mut Stride, level: &Level) {
        stride.y = 0.0;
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
