//! Finds a route that reaches milestones in a level that nobody has played yet.
//!
//! Usage: `find_mission LEVEL_FILE LONGEST_ROUTE SEED GAMES_KEPT[,GAMES_KEPT...] MILESTONE...`, with the
//! entrance in the standard input. The milestones, in their order: `visit:COLUMN:ROW`, `freeze:ENEMIES`
//! for enemies frozen at the same time, `portal` and `exit`.
//!
//! It searches once for each number of games kept, and tells on the standard error when it finds a quicker
//! route. At the end it writes the quickest one like `find_routes`, or nothing.

use std::error::Error;
use std::io::read_to_string;
use std::path::Path;
use std::time::Instant;

use fast_game::{Cell, Level, Milestone, Mission, MissionEffort, Route};

const SEARCHES: u32 = 4;

fn main() -> Result<(), Box<dyn Error>> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let [level, longest_route, seed, games_kept, milestones @ ..] = &arguments[..] else {
        return Err("usage: find_mission LEVEL_FILE LONGEST_ROUTE SEED GAMES_KEPT[,...] MILESTONE...".into());
    };
    if milestones.is_empty() {
        return Err("give at least one milestone".into());
    }
    let clock = Instant::now();
    let level = Level::load(Path::new(level))?;
    let entrance = read_to_string(std::io::stdin())?.trim().parse()?;
    let milestones =
        milestones.iter().map(|milestone| read_milestone(milestone)).collect::<Result<_, _>>()?;
    let mission = Mission::new(&level, entrance, milestones)?;
    let mut longest_route = longest_route.parse()?;
    let mut quickest: Option<Route> = None;
    for games_kept in games_kept.split(',') {
        let effort = MissionEffort {
            games_kept: games_kept.parse()?,
            longest_route,
            searches: SEARCHES,
            seed: seed.parse()?,
        };
        if let Some(route) = mission.find_routes(effort).into_iter().next() {
            longest_route = route.frames().saturating_sub(1);
            quickest = Some(route);
        }
        let frames = quickest.as_ref().map_or("no route".to_owned(), |route| route.frames().to_string());
        eprintln!("{games_kept} {frames} {:.3}", clock.elapsed().as_secs_f64());
    }
    if let Some(route) = quickest {
        println!("0 {} {}", route.frames(), route.holds());
    }
    Ok(())
}

fn read_milestone(text: &str) -> Result<Milestone, Box<dyn Error>> {
    match text.split(':').collect::<Vec<_>>()[..] {
        ["visit", column, row] => Ok(Milestone::Visit(Cell { column: column.parse()?, row: row.parse()? })),
        ["freeze", enemies] => Ok(Milestone::Frozen(enemies.parse()?)),
        ["portal"] => Ok(Milestone::PortalOpen),
        ["exit"] => Ok(Milestone::Exit),
        _ => Err(format!("unknown milestone: {text}").into()),
    }
}
