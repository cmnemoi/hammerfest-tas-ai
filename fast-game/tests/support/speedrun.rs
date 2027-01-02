//! The levels that the real game played, one after the other, in the speedrun without objects.
#![allow(dead_code, reason = "each file of tests uses a part of it")]

use std::path::Path;

use fast_game::{Entrance, Game, Keys, Level, Outcome};

const SPEEDRUN: &str = "../tas/route.json";
const LEVELS: &str = "../hammerfest-tas/games/hammerfest-deluxe/src/levels/adventure/level";
const OTHER_DIMENSIONS: &str = "../hammerfest-tas/games/hammerfest-deluxe/src/levels/deepnight";
pub const CAVE_OF_NAUSEA: &str = "\"97.0\"";
const SMALL_BONUS_ROOM: &str = "\"6.0\"";

pub struct PlayedLevel {
    /// As in the file: the cave of nausea is `"97.0"`.
    pub name: String,
    pub entrance: String,
    pub keys: Vec<Keys>,
}

impl PlayedLevel {
    pub fn play_again<'level>(&self, level: &'level Level) -> Game<'level> {
        leave(level, self.entrance.parse().unwrap(), &self.keys)
    }
}

pub fn played_levels() -> Vec<PlayedLevel> {
    played_levels_of(SPEEDRUN)
}

pub fn played_levels_of(file: &str) -> Vec<PlayedLevel> {
    let speedrun = std::fs::read_to_string(file).unwrap();
    speedrun.lines().filter(|line| line.contains("\"holds\"")).map(read).collect()
}

pub fn leave<'level>(level: &'level Level, entrance: Entrance, keys: &[Keys]) -> Game<'level> {
    let mut game = Game::start(level, entrance);
    for &keys in keys {
        assert_eq!(game.outcome(), Outcome::Playing);
        game.play(keys);
    }
    assert_eq!(game.outcome(), Outcome::Left);
    game
}

pub fn level(name: &str) -> Level {
    let path = match name {
        CAVE_OF_NAUSEA => format!("{OTHER_DIMENSIONS}/Dimension 97 - Caverne de la nausee/level125.lvl"),
        SMALL_BONUS_ROOM => format!("{OTHER_DIMENSIONS}/Dimension 06 - Petite salle bonus/level033.lvl"),
        number => format!("{LEVELS}{number:0>3}.lvl"),
    };
    Level::load(Path::new(&path)).unwrap()
}

fn read(line: &str) -> PlayedLevel {
    let between = |start: &str, end: &str| line.split_once(start).unwrap().1.split_once(end).unwrap().0;
    let keys = between("\"holds\": [[", "]]").split("], [").flat_map(|hold| {
        let (keys, frames) = hold.split_once(", ").unwrap();
        let keys = keys.trim_matches('"');
        let keys: Keys = if keys.is_empty() { "-" } else { keys }.parse().unwrap();
        vec![keys; frames.parse().unwrap()]
    });
    PlayedLevel {
        name: between("\"level\": ", ",").to_owned(),
        entrance: between("\"entrance\": \"", "\"").to_owned(),
        keys: keys.collect(),
    }
}
