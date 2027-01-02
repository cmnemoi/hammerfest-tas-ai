//! Looks for quicker ways through the levels of a recorded run, after which the rest of the run stays the same.
//!
//! Usage: `find_shortcuts PASSES SEARCHES CHANGES_IN_A_SEARCH SEED [crystal]`, with three lines per level in the standard input:
//! its file, its entrance, then its keys. They are empty for a level that the fast game does not know. With
//! `crystal`, the run ends when Igor takes the big crystal of an order.
//!
//! It writes one shortcut per line: the number of the level in the input from 0, how many frames it takes, then
//! the keys, like `find_routes`.

use std::error::Error;
use std::io::read_to_string;
use std::path::Path;

use fast_game::{Goal, Level, RecordedLevel, ShortcutEffort, find_shortcuts, read_holds};

const USAGE: &str = "usage: find_shortcuts PASSES SEARCHES CHANGES_IN_A_SEARCH SEED [crystal]";

fn main() -> Result<(), Box<dyn Error>> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let (passes, searches, changes, seed, goal) = match &arguments[..] {
        [passes, searches, changes, seed] => (passes, searches, changes, seed, Goal::LeaveTheLastLevel),
        [passes, searches, changes, seed, goal] if goal == "crystal" => {
            (passes, searches, changes, seed, Goal::TakeTheCrystal)
        }
        _ => return Err(USAGE.into()),
    };
    let effort = ShortcutEffort {
        passes: passes.parse()?,
        searches: searches.parse()?,
        changes_in_a_search: changes.parse()?,
        seed: seed.parse()?,
    };
    let input = read_to_string(std::io::stdin())?;
    let lines: Vec<&str> = input.lines().collect();
    let (levels_described, []) = lines.as_chunks::<3>() else {
        return Err("give three lines per level: its file, its entrance and its keys".into());
    };
    let levels: Vec<Option<Level>> =
        levels_described.iter().map(|[file, ..]| load_if_known(file)).collect::<Result<_, _>>()?;
    let mut run = Vec::with_capacity(levels.len());
    for (level, [_, entrance, keys]) in levels.iter().zip(levels_described) {
        run.push(match level {
            Some(level) => {
                Some(RecordedLevel { level, entrance: entrance.parse()?, keys: read_holds(keys)? })
            }
            None => None,
        });
    }
    for shortcut in find_shortcuts(run, goal, effort) {
        println!("{} {} {}", shortcut.place, shortcut.route.frames(), shortcut.route.holds());
    }
    Ok(())
}

fn load_if_known(file: &str) -> Result<Option<Level>, Box<dyn Error>> {
    Ok(if file.is_empty() { None } else { Some(Level::load(Path::new(file))?) })
}
