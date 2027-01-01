use crate::entrance::{Entrance, LockedKeys};
use crate::geometry::Position;
use crate::keys::Direction;
use crate::shaking::Shaking;

const LAST_CYCLE_OF_A_SHIELD: f64 = 1.0;
/// The real game writes fewer digits than it uses.
const ROUNDING: f64 = 1e-6;

/// What a level gives to the next one, when Igor leaves it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Inheritance {
    pub x: f64,
    pub facing: Direction,
    pub falling_from: Option<f64>,
    pub is_shielded: bool,
    pub locked_keys: LockedKeys,
    pub dice: u32,
    /// How many letters of CRYSTAL the next level draws, if it has a place for its objects.
    pub letters: usize,
    pub shaking: Shaking,
}

impl Inheritance {
    /// How Igor enters the next level with this inheritance, from the entrance that the real game recorded
    /// after the usual one. What is the same in both stays as it was recorded.
    pub fn entrance_instead_of(self, usual: Inheritance, recorded: Entrance) -> Entrance {
        let mut entrance = recorded;
        if self.dice != usual.dice {
            entrance.dice = self.dice;
        }
        if recorded.letters_to_draw > 0 {
            entrance.letters_to_draw = self.letters;
        }
        if self.shaking != usual.shaking {
            entrance.shaking = self.shaking;
        }
        entrance.locked_keys = self.locked_keys;
        if usual.keeps_igor_in_his_column(&recorded) {
            entrance.position = Position { x: self.x, ..recorded.position };
            entrance.facing = self.facing;
            entrance.falling_from = self.falling_from;
            if self.is_shielded != usual.is_shielded {
                entrance.shield_left = if self.is_shielded { LAST_CYCLE_OF_A_SHIELD } else { 0.0 };
            }
        }
        entrance
    }

    /// An umbrella or a door takes him to a place that does not depend on where he was.
    pub fn keeps_igor_in_his_column(&self, next: &Entrance) -> bool {
        (self.x - next.position.x).abs() < ROUNDING
    }
}
