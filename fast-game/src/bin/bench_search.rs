//! Measures what a guess of the search is worth, from fixed entrances recorded in the real game.
//!
//! Usage: `bench_search HEURISTICS SECONDS_PER_SEARCH FIRST_SEED LAST_SEED < bench/entrances.txt`
//!
//! Every search has the same time to compute, whatever it does with it. One line per search: the
//! level, the number of the entrance in the input, the seed, and the frames of the best route or `-`.

use std::error::Error;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::Duration;

use fast_game::{Effort, Entrance, Heuristics, Level, Plan, find_routes_within};

const LEVELS: &str =
    concat!(env!("CARGO_MANIFEST_DIR"), "/../hammerfest-tas/games/hammerfest-deluxe/src/levels/adventure");
const PLANS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../analysis/plans");
/// Far fewer than in the real searches: half a second is then enough to find a route most of the time.
const GAMES_KEPT: usize = 5;
const EFFORT: Effort = Effort {
    games_kept: GAMES_KEPT,
    explorations_in_a_round: 4,
    rounds: 0,
    longest_route: 900,
    improvements_tried: 0,
    routes_wanted: 5,
    heuristics: Heuristics::NONE,
    plan: None,
    seed: 0,
};

struct Case {
    level_number: String,
    entrance_number: usize,
    entrance: Entrance,
    seed: u32,
}

fn main() -> Result<(), Box<dyn Error>> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let [heuristics, seconds, first_seed, last_seed] = &arguments[..] else {
        return Err("usage: bench_search HEURISTICS SECONDS_PER_SEARCH FIRST_SEED LAST_SEED".into());
    };
    let computing = Duration::from_secs_f64(seconds.parse()?);
    let heuristics: Heuristics = heuristics.parse()?;
    let mut cases = Vec::new();
    for (entrance_number, line) in std::io::stdin().lines().enumerate() {
        let line = line?;
        let level_number = line.split(' ').nth(1).ok_or("an entrance starts with `level N`")?;
        for seed in first_seed.parse()?..=last_seed.parse()? {
            let level_number = level_number.to_owned();
            cases.push(Case { level_number, entrance_number, entrance: line.parse()?, seed });
        }
    }
    let next_case = AtomicUsize::new(0);
    thread::scope(|scope| {
        for _ in 0..thread::available_parallelism().map_or(1, usize::from) {
            scope.spawn(|| {
                while let Some(case) = cases.get(next_case.fetch_add(1, Ordering::Relaxed)) {
                    println!("{}", measure(case, heuristics, computing));
                }
            });
        }
    });
    Ok(())
}

fn measure(case: &Case, heuristics: Heuristics, computing: Duration) -> String {
    let Case { level_number, entrance_number, entrance, seed } = case;
    let level = Level::load(Path::new(&format!("{LEVELS}/level{level_number:0>3}.lvl")))
        .expect("the levels come with the submodule: git submodule update --init --recursive");
    let plan = std::fs::read_to_string(format!("{PLANS}/{level_number:0>3}.toml")).ok();
    let plan: Option<Plan> = plan.map(|text| text.parse().expect("tas/check_plans.py checks the plans"));
    let effort = Effort { heuristics, plan: plan.as_ref(), seed: *seed, ..EFFORT };
    let routes = find_routes_within(computing, &level, *entrance, effort);
    let frames = routes.first().map_or("-".to_owned(), |route| route.frames().to_string());
    format!("{level_number} {entrance_number} {seed} {frames}")
}
