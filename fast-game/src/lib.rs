//! The rules of Hammerfest without graphics, to play thousands of games per second.
//!
//! The names follow the domain, not the original source. The tests compare every frame with
//! recordings of the real game, so a rule that differs from it is a bug here.

mod body;
mod bomb;
mod clock;
mod crowd;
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
mod saw;
mod search;
mod shaking;
mod shot;
mod spear;
mod stage;

pub use bomb::BombKind;
pub use enemy::Condition;
pub use entrance::{Entrance, UnreadableEntrance};
pub use game::{Game, Outcome};
pub use geometry::{Cell, Position, Velocity};
pub use keys::{Direction, Keys, UnknownKey};
pub use level::{EnemyKind, EnemySpawn, Level, LevelError, Ray, Tile};
pub use options::{Options, RefusedOptions};
pub use search::{
    Effort, Heuristics, OrderEffort, Route, find_order_routes, find_routes, find_routes_within,
};
pub use shaking::Shaking;
