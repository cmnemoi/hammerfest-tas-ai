//! Search one level from an entrance on stdin. No reference inputs are accepted.

use std::error::Error;
use std::io::read_to_string;
use std::path::Path;
use std::time::Instant;

use fast_game::{Cell, Entrance, Game, Goal, Level, Paths, Route, mission_routes};

fn goal(word: &str) -> Result<Goal, Box<dyn Error>> {
    match word.split(':').collect::<Vec<_>>().as_slice() {
        ["exit"] => Ok(Goal::Exit),
        ["portal"] => Ok(Goal::PortalOpen),
        ["freeze", count] => Ok(Goal::Frozen(count.parse()?)),
        ["visit", column, row] => Ok(Goal::Visit(Cell { column: column.parse()?, row: row.parse()? })),
        _ => Err(format!("unknown goal {word}").into()),
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let arguments: Vec<_> = std::env::args().skip(1).collect();
    let [file, horizon, target, seed, widths, objectives @ ..] = arguments.as_slice() else {
        return Err("usage: mission LEVEL_FILE HORIZON TARGET SEED WIDTHS GOAL...".into());
    };
    let mut horizon: usize = horizon.parse()?;
    let target: usize = target.parse()?;
    let seed: u32 = seed.parse()?;
    let widths = widths.split(',').map(str::parse::<usize>).collect::<Result<Vec<_>, _>>()?;
    let goals = objectives.iter().map(|word| goal(word)).collect::<Result<Vec<_>, _>>()?;
    if goals.is_empty() || widths.contains(&0) || horizon == 0 {
        return Err("give at least one goal and positive widths and horizon".into());
    }
    let level = Level::load(Path::new(file))?;
    let entrance: Entrance = read_to_string(std::io::stdin())?.trim().parse()?;
    let started = Instant::now();
    let paths = Paths::of(&level, entrance.way_out, true);
    let start = Game::start(&level, entrance);
    let seeds = [0, 1, 2, 3].map(|offset| seed.wrapping_add(offset));
    let mut best: Option<Route> = None;
    for width in widths {
        let routes = mission_routes(&start, &paths, &goals, width, horizon, &seeds);
        if let Some(route) = routes.into_iter().next() {
            horizon = route.frames().saturating_sub(1);
            best = Some(route);
        }
        let frames = best.as_ref().map(Route::frames);
        eprintln!("width={width} best={frames:?} elapsed={:?}", started.elapsed());
        if frames.is_some_and(|count| count <= target) {
            break;
        }
    }
    if let Some(route) = best {
        println!("0 {} {}", route.frames(), route.holds());
    }
    Ok(())
}
