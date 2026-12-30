//! The rules of Hammerfest without graphics, to play thousands of games per second.
//!
//! The names follow the domain, not the original source. The tests compare every frame with
//! recordings of the real game, so a rule that differs from it is a bug here.

mod geometry;
mod level;

pub use geometry::{Cell, Position};
pub use level::{EnemyKind, EnemySpawn, Level, LevelError, Tile};
