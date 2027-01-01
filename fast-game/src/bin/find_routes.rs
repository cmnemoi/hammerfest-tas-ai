//! Looks for quick ways out of a level, from the entrances given in the standard input.
//!
//! Usage: `find_routes LEVEL_FILE ROUNDS ROUTES_WANTED [SEED]`
//!
//! It writes one route per line: the place of the entrance in the input, how many frames it
//! takes, then the keys: `0 12 L*3 RU*8 -*1`.

use std::error::Error;
use std::path::Path;

use fast_game::{Effort, Entrance, Heuristics, Level, find_routes};

const GAMES_KEPT: usize = 200;
const EXPLORATIONS_IN_A_ROUND: usize = 16;
const IMPROVEMENTS_TRIED: usize = 5000;
const LONGEST_ROUTE: usize = 1500;
const LONGEST_ROUTE_AGAINST_TUBERCULOZ: usize = 4000;

fn main() -> Result<(), Box<dyn Error>> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let (required, seed) = arguments.split_at(arguments.len().min(3));
    let ([level, rounds, routes_wanted], [] | [_]) = (required, seed) else {
        return Err("usage: find_routes LEVEL_FILE ROUNDS ROUTES_WANTED [SEED]".into());
    };
    let level = Level::load(Path::new(level))?;
    let mut effort = Effort {
        games_kept: GAMES_KEPT,
        explorations_in_a_round: EXPLORATIONS_IN_A_ROUND,
        rounds: rounds.parse()?,
        longest_route: LONGEST_ROUTE,
        improvements_tried: IMPROVEMENTS_TRIED,
        routes_wanted: routes_wanted.parse()?,
        heuristics: Heuristics::PROVEN,
        seed: seed.first().map_or(Ok(0), |seed| seed.parse())?,
    };
    for (place, line) in std::io::stdin().lines().enumerate() {
        let entrance: Entrance = line?.parse()?;
        if entrance.has_tuberculoz {
            effort.longest_route = LONGEST_ROUTE_AGAINST_TUBERCULOZ;
        }
        for route in find_routes(&level, entrance, effort) {
            println!("{place} {} {}", route.frames(), route.holds());
        }
    }
    Ok(())
}
