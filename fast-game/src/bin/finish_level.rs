//! Looks for a way to finish a hard level, one fruit after the other.
//!
//! Usage: `finish_level [--leaps] [--ambushes] LEVEL_FILE PASSES ROUTES_WANTED [SEED [EXPLORATIONS [BEGINNINGS_KEPT [LONGEST_STEP [LONGEST_ROUTE]]]]]`
//!
//! Some levels need more, which takes some time:
//! - with `--leaps`, it learns to leap to the far ledges;
//! - with `--ambushes`, it waits for another fruit to come near the one that outlives the others.
//!
//! It reads entrances and writes routes like `find_routes`.

use std::error::Error;
use std::path::Path;

use fast_game::{HuntEffort, Level, Tricks, kill_one_by_one};

fn main() -> Result<(), Box<dyn Error>> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let (tricks, arguments): (Vec<String>, Vec<String>) =
        arguments.into_iter().partition(|argument| argument.starts_with("--"));
    let has_trick = |name: &str| tricks.iter().any(|trick| trick == name);
    let tricks = Tricks { leaps_to_far_ledges: has_trick("--leaps"), ambushes: has_trick("--ambushes") };
    let [level, numbers @ ..] = &arguments[..] else {
        return Err(
            "usage: finish_level [--leaps] [--ambushes] LEVEL_FILE PASSES ROUTES_WANTED [SEED [EXPLORATIONS [BEGINNINGS_KEPT [LONGEST_STEP [LONGEST_ROUTE]]]]]".into()
        );
    };
    let numbers: Vec<usize> = numbers.iter().map(|number| number.parse()).collect::<Result<_, _>>()?;
    let number = |place: usize, otherwise: usize| numbers.get(place).copied().unwrap_or(otherwise);
    let effort = HuntEffort {
        passes: number(0, 3),
        routes_wanted: number(1, 24),
        seed: number(2, 0) as u32,
        explorations_from_a_step: number(3, 96),
        beginnings_kept: number(4, 200),
        longest_step: number(5, 400),
        longest_route: number(6, 4000),
        tricks,
    };
    let level = Level::load(Path::new(level))?;
    for (place, line) in std::io::stdin().lines().enumerate() {
        for route in kill_one_by_one(&level, line?.parse()?, effort, |news| eprintln!("{news}")) {
            println!("{place} {} {}", route.frames(), route.holds());
        }
    }
    Ok(())
}
