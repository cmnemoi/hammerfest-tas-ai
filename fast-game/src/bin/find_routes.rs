//! Looks for quick ways out of a level, from the entrances given in the standard input.
//!
//! Usage: `find_routes LEVEL_FILE ROUNDS ROUTES_WANTED`
//!
//! It writes one route per line: the place of the entrance in the input, how many frames it
//! takes, then the keys: `0 12 L*3 RU*8 -*1`.

use std::error::Error;
use std::path::Path;

use fast_game::{Effort, Entrance, Heuristics, Level, Route, find_routes};

const GAMES_KEPT: usize = 200;
const EXPLORATIONS_IN_A_ROUND: usize = 16;
const IMPROVEMENTS_TRIED: usize = 5000;
const LONGEST_ROUTE: usize = 900;

fn main() -> Result<(), Box<dyn Error>> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let [level, rounds, routes_wanted] = &arguments[..] else {
        return Err("usage: find_routes LEVEL_FILE ROUNDS ROUTES_WANTED".into());
    };
    let level = Level::load(Path::new(level))?;
    let effort = Effort {
        games_kept: GAMES_KEPT,
        explorations_in_a_round: EXPLORATIONS_IN_A_ROUND,
        rounds: rounds.parse()?,
        longest_route: LONGEST_ROUTE,
        improvements_tried: IMPROVEMENTS_TRIED,
        routes_wanted: routes_wanted.parse()?,
        heuristics: Heuristics::PROVEN,
        plan: None,
        seed: 0,
    };
    for (place, line) in std::io::stdin().lines().enumerate() {
        let entrance: Entrance = line?.parse()?;
        for route in find_routes(&level, entrance, effort) {
            println!("{place} {} {}", route.frames(), holds_of(&route));
        }
    }
    Ok(())
}

fn holds_of(route: &Route) -> String {
    let holds = route.keys.chunk_by(|before, after| before == after);
    holds.map(|hold| format!("{}*{}", hold[0], hold.len())).collect::<Vec<_>>().join(" ")
}
