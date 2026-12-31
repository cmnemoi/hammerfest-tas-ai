//! Looks for quick ways to do the order 15.11.1 of Les derniers ordres and take its crystal, from the
//! entrance given in the standard input.
//!
//! Usage: `find_order LEVEL_FILE ROUNDS ROUTES_WANTED SEED`
//!
//! It writes one route per line, like `find_routes`.

use std::error::Error;
use std::path::Path;

use fast_game::{Entrance, Level, OrderEffort, find_order_routes};

fn main() -> Result<(), Box<dyn Error>> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let [level, rounds, routes_wanted, seed] = &arguments[..] else {
        return Err("usage: find_order LEVEL_FILE ROUNDS ROUTES_WANTED SEED".into());
    };
    let level = Level::load(Path::new(level))?;
    let effort =
        OrderEffort { rounds: rounds.parse()?, routes_wanted: routes_wanted.parse()?, seed: seed.parse()? };
    for (place, line) in std::io::stdin().lines().enumerate() {
        let entrance: Entrance = line?.parse()?;
        for route in find_order_routes(&level, entrance, effort) {
            println!("{place} {} {}", route.frames(), route.holds());
        }
    }
    Ok(())
}
