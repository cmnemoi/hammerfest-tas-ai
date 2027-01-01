//! The rules of Hammerfest without graphics, to play thousands of games per second.
//!
//! The names follow the domain, not the original source. The tests compare every frame with
//! recordings of the real game, so a rule that differs from it is a bug here.

/// Games are copied all the time: the allocator of the system is slow at that.
#[global_allocator]
static ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;

mod ball_of_fire;
mod bat;
mod body;
mod bomb;
mod bomb_pictures;
mod clock;
mod combos;
mod contrees;
mod course;
mod crowd;
mod crystal;
mod dice;
mod elevator;
mod enemy;
mod entrance;
mod game;
mod geometry;
mod gifts;
mod glasses;
mod glint;
mod hurry_up;
mod igor;
mod inheritance;
mod keys;
mod letters;
mod level;
mod ninjutsu;
mod options;
mod particle;
mod piece;
mod portal;
mod saw;
mod scripted_objects;
mod search;
mod shaking;
mod shot;
mod spear;
mod special_object;
mod stage;
mod torch;
mod treasure;
mod tuberculoz;

pub use bat::{Bat, Guard};
pub use bomb::BombKind;
pub use enemy::{Condition, Enemy};
pub use entrance::{Entrance, LockedKeys, UnreadableEntrance};
pub use game::{Game, Outcome};
pub use geometry::{Cell, Position, Velocity};
pub use inheritance::Inheritance;
pub use keys::{Direction, Keys, UnknownKey, UnreadableHold, read_holds};
pub use letters::{Letter, Letters, NotALetter};
pub use level::{EnemyKind, EnemySpawn, Level, LevelError, Ray, Tile};
pub use options::{Options, RefusedOptions};
pub use portal::WayOut;
pub use search::{
    Effort, FightEffort, Goal, Heuristics, HuntEffort, KnownOrder, LuckEffort, OrderEffort, RecordedLevel,
    Route, Shortcut, ShortcutEffort, Tricks, UmbrellaEffort, UnknownOrder, Wish, find_fights,
    find_more_shortcuts, find_order_routes, find_routes, find_routes_within, find_shortcuts,
    find_umbrella_routes, finish_otherwise, kill_one_by_one, make_a_wish_come_true,
};
pub use shaking::Shaking;
pub use treasure::{ODDS, Treasure, treasure_of};
pub use tuberculoz::Tuberculoz;
