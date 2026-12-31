//! Looks for quick ways to do an order of Les derniers ordres and take its crystal, from the
//! entrance given in the standard input.
//!
//! Usage: `find_order NAME LEVEL_FILE ROUNDS ROUTES_WANTED SEED`
//!
//! It writes one route per line, like `find_routes`.

use std::error::Error;
use std::path::Path;

use fast_game::{Entrance, KnownOrder, Level, OrderEffort, find_order_routes};

fn main() -> Result<(), Box<dyn Error>> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let [name, level, rounds, routes_wanted, seed] = &arguments[..] else {
        return Err("usage: find_order NAME LEVEL_FILE ROUNDS ROUTES_WANTED SEED".into());
    };
    let order: KnownOrder = name.parse()?;
    let level = Level::load(Path::new(level))?;
    let effort =
        OrderEffort { rounds: rounds.parse()?, routes_wanted: routes_wanted.parse()?, seed: seed.parse()? };
    for (place, line) in std::io::stdin().lines().enumerate() {
        let entrance: Entrance = line?.parse()?;
        for route in find_order_routes(order, &level, entrance, effort) {
            println!("{place} {} {}", route.frames(), route.holds());
        }
    }
    Ok(())
}
