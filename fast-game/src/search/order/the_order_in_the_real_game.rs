//! The order 15.11.1 as the real game played it, for the tests of the search.

use std::path::Path;
use std::sync::OnceLock;

use crate::game::Game;
use crate::keys::Keys;
use crate::level::Level;

const LEVEL: &str = "../hammerfest-tas/games/derniers-ordres/src/levels/deepnight/15.11.1/01.lvl";
const RECORDING: &str = include_str!("../../../tests/recordings/the_order_15_11_1.txt");

pub fn start() -> Game<'static> {
    static THE_LEVEL: OnceLock<Level> = OnceLock::new();
    let level = THE_LEVEL.get_or_init(|| Level::load(Path::new(LEVEL)).unwrap());
    let (entrance, _) = RECORDING.split_once(" bombs ").unwrap();
    Game::start(level, entrance.parse().unwrap())
}

pub fn keys_played() -> Vec<Keys> {
    let frames = RECORDING.lines().skip(1);
    frames.map(|frame| frame.split(' ').next().unwrap().parse().unwrap()).collect()
}
