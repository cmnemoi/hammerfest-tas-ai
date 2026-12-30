use crate::geometry::{Position, Velocity};
use crate::keys::Direction;
use crate::shaking::Shaking;

/// What a level inherits from the one before it. With the same entrance and the same keys, a
/// level is always played the same way.
#[derive(Clone, Copy, Debug)]
pub struct Entrance {
    /// Igor enters where he left the previous level, above the screen.
    pub position: Position,
    pub velocity: Velocity,
    pub facing: Direction,
    /// Where his last fall started, in the previous level: only a landing makes the game forget it.
    pub falling_from: Option<f64>,
    pub shield_left: f64,
    pub cycles_per_frame: f64,
    pub cycles_per_frame_before_transition: f64,
    pub dice: u32,
    /// The items of the level roll dice before its enemies appear.
    pub rolls_for_the_items: usize,
    pub shaking: Shaking,
}
