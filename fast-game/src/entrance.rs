use crate::geometry::{Position, Velocity};

/// What a level inherits from the one before it. With the same entrance and the same keys, a
/// level is always played the same way.
#[derive(Clone, Copy, Debug)]
pub struct Entrance {
    /// Igor enters where he left the previous level, above the screen.
    pub position: Position,
    pub velocity: Velocity,
    pub shield_left: f64,
    pub cycles_per_frame: f64,
    pub cycles_per_frame_before_transition: f64,
    pub dice: u32,
    pub shaking: Shaking,
}

/// The screen shakes for some cycles after a blast. It rolls dice at each frame.
#[derive(Clone, Copy, Debug, Default)]
pub struct Shaking {
    pub left: f64,
    pub power: f64,
    pub total: f64,
}
