//! The rules of Hammerfest without graphics, to play thousands of games per second.
//!
//! The names follow the domain, not the original source. The tests compare every frame with
//! recordings of the real game, so a rule that differs from it is a bug here.

mod body;
mod clock;
mod entrance;
mod game;
mod geometry;
mod igor;
mod keys;
mod level;

pub use entrance::{Entrance, Shaking};
pub use game::{Game, Outcome};
pub use geometry::{Cell, Position, Velocity};
pub use keys::{Direction, Keys, UnknownKey};
pub use level::{EnemyKind, EnemySpawn, Level, LevelError, Tile};
