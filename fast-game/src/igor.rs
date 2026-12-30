use crate::body::Body;
use crate::clock::Clock;
use crate::geometry::{Position, Velocity};
use crate::keys::Keys;

/// Two unlocked options of the game, nightmare and boost, make Igor faster.
const WALKING_SPEED: f64 = 4.3 * 1.6;
const JUMP_SPEED: f64 = 18.7;
const BRAKING_FRICTION: f64 = 0.70;
const BRAKING_FACTOR: f64 = 0.8;
const FALL_FACTOR: f64 = 1.1;

/// How Igor enters the level.
#[derive(Clone, Copy, Debug)]
pub struct Arrival {
    pub position: Position,
    pub velocity: Velocity,
}

#[derive(Clone, Copy, Debug)]
pub struct Igor {
    pub body: Body,
}

impl Igor {
    pub fn arriving(arrival: Arrival) -> Igor {
        let Arrival { position, velocity } = arrival;
        Igor { body: Body { position, velocity, fall_factor: FALL_FACTOR, is_stable: false } }
    }

    pub fn obey(&mut self, keys: Keys, clock: Clock) {
        match keys.direction {
            Some(direction) => self.body.velocity.x = direction.sign() * WALKING_SPEED,
            None => self.body.velocity.x *= clock.friction(BRAKING_FRICTION) * BRAKING_FACTOR,
        }
        if self.body.is_stable && keys.jump {
            self.body.velocity.y = -JUMP_SPEED;
        }
    }
}
