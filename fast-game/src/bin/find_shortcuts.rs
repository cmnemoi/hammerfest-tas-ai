//! Looks for quicker ways through the levels of a recorded run, after which the rest of the run stays the same.
//!
//! Usage: `find_shortcuts PASSES SEARCHES CHANGES_IN_A_SEARCH SEED exit|crystal [SHORTCUTS...]`, with three lines per level
//! in the standard input: its file, its entrance, then its keys. They are empty for a level that the fast game does not
//! know. With `crystal`, the run ends when Igor takes the big crystal of an order.
//!
//! It writes one shortcut per line: the number of the level in the input from 0, how many frames it takes, then
//! the keys, like `find_routes`.
//!
//! `SHORTCUTS` are files of such lines, found with other seeds or on other machines. The search starts from the run
//! that they have shortened. With 0 passes, it only puts them together.

use std::error::Error;
use std::fs;
use std::io::read_to_string;
use std::path::Path;

use fast_game::{
    Goal, Level, RecordedLevel, Route, Shortcut, ShortcutEffort, find_more_shortcuts, read_holds,
};

const USAGE: &str =
    "usage: find_shortcuts PASSES SEARCHES CHANGES_IN_A_SEARCH SEED exit|crystal [SHORTCUTS...]";

fn main() -> Result<(), Box<dyn Error>> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let [passes, searches, changes, seed, goal, files_of_shortcuts @ ..] = &arguments[..] else {
        return Err(USAGE.into());
    };
    let goal = match goal.as_str() {
        "exit" => Goal::LeaveTheLastLevel,
        "crystal" => Goal::TakeTheCrystal,
        _ => return Err(USAGE.into()),
    };
    let effort = ShortcutEffort {
        passes: passes.parse()?,
        searches: searches.parse()?,
        changes_in_a_search: changes.parse()?,
        seed: seed.parse()?,
    };
    let mut known = Vec::new();
    for file in files_of_shortcuts {
        known.extend(read_shortcuts(&fs::read_to_string(file).map_err(|error| format!("{file}: {error}"))?)?);
    }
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
    for shortcut in find_more_shortcuts(run, goal, &known, effort) {
        println!("{} {} {}", shortcut.place, shortcut.route.frames(), shortcut.route.holds());
    }
    Ok(())
}

fn load_if_known(file: &str) -> Result<Option<Level>, Box<dyn Error>> {
    Ok(if file.is_empty() { None } else { Some(Level::load(Path::new(file))?) })
}

fn read_shortcuts(text: &str) -> Result<Vec<Shortcut>, Box<dyn Error>> {
    let read = |line: &str| -> Result<Shortcut, Box<dyn Error>> {
        let mut words = line.splitn(3, ' ');
        let (Some(place), Some(_frames), Some(holds)) = (words.next(), words.next(), words.next()) else {
            return Err(format!("not a shortcut: {line}").into());
        };
        let route = Route { keys: read_holds(holds)?, bombs_for_nothing: 0 };
        Ok(Shortcut { place: place.parse()?, route })
    };
    text.lines().map(read).collect()
}
