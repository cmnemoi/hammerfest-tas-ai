//! The rules of Hammerfest without graphics, to play thousands of games per second.
//!
//! The names follow the domain, not the original source. The tests compare every frame with
//! recordings of the real game, so a rule that differs from it is a bug here.

mod body;
mod bomb;
mod clock;
mod dice;
mod enemy;
mod entrance;
mod game;
mod geometry;
mod igor;
mod keys;
mod letters;
mod level;
mod options;
mod particle;
mod pip;
mod plan;
mod search;
mod shaking;
mod stage;

pub use bomb::BombKind;
pub use enemy::Condition;
pub use entrance::{Entrance, UnreadableEntrance};
pub use game::{Game, Outcome};
pub use geometry::{Cell, Position, Velocity};
pub use keys::{Direction, Keys, UnknownKey};
pub use level::{EnemyKind, EnemySpawn, Level, LevelError, Ray, Tile};
pub use options::{Options, RefusedOptions};
pub use plan::{Plan, UnreadablePlan};
pub use search::{Effort, Heuristics, Route, find_routes, find_routes_within};
pub use shaking::Shaking;
