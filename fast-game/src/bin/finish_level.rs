//! Looks for a way to finish a hard level, one fruit after the other.
//!
//! Usage: `finish_level [--leaps] [--ambushes] [--quickest] [--crowds] LEVEL_FILE PASSES ROUTES_WANTED [SEED [EXPLORATIONS [BEGINNINGS_KEPT [LONGEST_STEP [LONGEST_ROUTE]]]]]`
//!
//! Some levels need more, which takes some time:
//! - with `--leaps`, it learns to leap to the far ledges;
//! - with `--ambushes`, it waits for another fruit to come near the one that outlives the others.
//!
//! It stops at the first way out. With `--quickest`, it plays all the passes to find a quicker one.
//!
//! With `--crowds`, each exploration keeps many games at once. It is slow, but some levels need it.
//!
//! It reads entrances and writes routes like `find_routes`.

use std::error::Error;
use std::path::Path;

use fast_game::{HuntEffort, Level, Tricks, kill_one_by_one};

fn main() -> Result<(), Box<dyn Error>> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let (flags, arguments): (Vec<String>, Vec<String>) =
        arguments.into_iter().partition(|argument| argument.starts_with("--"));
    let has_flag = |name: &str| flags.iter().any(|flag| flag == name);
    let tricks = Tricks { leaps_to_far_ledges: has_flag("--leaps"), ambushes: has_flag("--ambushes") };
    let [level, numbers @ ..] = &arguments[..] else {
        return Err(
            "usage: finish_level [--leaps] [--ambushes] [--quickest] [--crowds] LEVEL_FILE PASSES ROUTES_WANTED [SEED [EXPLORATIONS [BEGINNINGS_KEPT [LONGEST_STEP [LONGEST_ROUTE]]]]]".into()
        );
    };
    let numbers: Vec<usize> = numbers.iter().map(|number| number.parse()).collect::<Result<_, _>>()?;
    let number = |place: usize, otherwise: usize| numbers.get(place).copied().unwrap_or(otherwise);
    let effort = HuntEffort {
        passes: number(0, 3),
        routes_wanted: number(1, 24),
        seed: number(2, 0) as u32,
        explorations_from_a_step: number(3, 96),
        explores_in_crowds: has_flag("--crowds"),
        beginnings_kept: number(4, 200),
        longest_step: number(5, 400),
        longest_route: number(6, 4000),
        keeps_looking_for_quicker_ways: has_flag("--quickest"),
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
