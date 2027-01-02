//! Looks for quick ways out of a level, from the entrances given in the standard input.
//!
//! Usage: `find_routes LEVEL_FILE ROUNDS ROUTES_WANTED [SEED [NEXT_LEVEL_FILE LEVELS_TO_SKIP]]`
//!
//! With `level013.lvl 2,3` at the end, it only keeps the routes after which level 13 hides an umbrella
//! that skips two or three levels.
//!
//! It writes one route per line: the place of the entrance in the input, how many frames it
//! takes, then the keys: `0 12 L*3 RU*8 -*1`.

use std::error::Error;
use std::path::Path;

use fast_game::{
    Effort, Entrance, FightEffort, Heuristics, Level, LuckEffort, Route, UmbrellaEffort, WayOut, Wish,
    find_fights, find_routes, find_umbrella_routes, make_a_wish_come_true,
};

const TASKS_IN_A_ROUND: usize = 64;
/// The search learns several times during each round of the command line.
const LESSONS_IN_A_ROUND: usize = 10;
const IMPROVEMENTS_TRIED: usize = 1000;
const GAMES_KEPT_FOR_AN_UMBRELLA: usize = 200;
const EXPLORATIONS_FOR_AN_UMBRELLA: usize = 16;
const LONGEST_ROUTE: usize = 1500;
/// A fight against Tuberculoz has ten steps: they share the explorations of a round.
const EXPLORATIONS_FROM_A_STEP: usize = 60;
const GAMES_KEPT_IN_A_FIGHT: usize = 80;
const BEGINNINGS_KEPT: usize = 200;
const ROUTES_CHANGED_FOR_LUCK: usize = 24;
const LUCK: LuckEffort = LuckEffort {
    changes_tried: 10_000,
    most_frames_lost: 30,
    routes_wanted: ROUTES_CHANGED_FOR_LUCK,
    seed: 0,
};

const USAGE: &str =
    "usage: find_routes LEVEL_FILE ROUNDS ROUTES_WANTED [SEED [NEXT_LEVEL_FILE LEVELS_TO_SKIP]]";

fn main() -> Result<(), Box<dyn Error>> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let [level, rounds, routes_wanted, others @ ..] = &arguments[..] else {
        return Err(USAGE.into());
    };
    let (seed, next) = match others {
        [] => (0, None),
        [seed] => (seed.parse()?, None),
        [seed, next_level, levels] => (
            seed.parse()?,
            Some((
                Level::load(Path::new(next_level))?,
                levels.split(',').map(str::parse).collect::<Result<Vec<u32>, _>>()?,
            )),
        ),
        _ => return Err(USAGE.into()),
    };
    let level = Level::load(Path::new(level))?;
    let wish = next.as_ref().map(|(next_level, levels)| Wish { next_level, levels_to_skip: levels.clone() });
    let search = Search { level, wish, rounds: rounds.parse()?, routes_wanted: routes_wanted.parse()?, seed };
    for (place, line) in std::io::stdin().lines().enumerate() {
        for route in search.routes_from(line?.parse()?) {
            println!("{place} {} {}", route.frames(), route.holds());
        }
    }
    Ok(())
}

struct Search<'level> {
    level: Level,
    wish: Option<Wish<'level>>,
    rounds: usize,
    routes_wanted: usize,
    seed: u32,
}

impl Search<'_> {
    fn routes_from(&self, entrance: Entrance) -> Vec<Route> {
        if entrance.way_out == WayOut::Umbrella {
            return self.umbrella_routes_from(entrance);
        }
        if entrance.has_tuberculoz {
            return self.fights_from(entrance);
        }
        let mut effort = Effort {
            tasks_in_a_round: TASKS_IN_A_ROUND,
            rounds: LESSONS_IN_A_ROUND * self.rounds,
            longest_route: LONGEST_ROUTE,
            improvements_tried: IMPROVEMENTS_TRIED,
            routes_wanted: self.routes_wanted,
            heuristics: Heuristics::PROVEN,
            seed: self.seed,
        };
        let Some(wish) = &self.wish else {
            return find_routes(&self.level, entrance, effort);
        };
        effort.routes_wanted = ROUTES_CHANGED_FOR_LUCK;
        let routes = find_routes(&self.level, entrance, effort);
        let luck = LuckEffort { routes_wanted: self.routes_wanted, seed: self.seed, ..LUCK };
        make_a_wish_come_true(&routes, &self.level, entrance, wish, luck)
    }

    fn fights_from(&self, entrance: Entrance) -> Vec<Route> {
        find_fights(&self.level, entrance, self.effort_of_a_fight())
    }

    fn effort_of_a_fight(&self) -> FightEffort {
        FightEffort {
            passes: self.rounds,
            explorations_from_a_step: EXPLORATIONS_FROM_A_STEP,
            games_kept: GAMES_KEPT_IN_A_FIGHT,
            beginnings_kept: BEGINNINGS_KEPT,
            routes_wanted: self.routes_wanted,
            seed: self.seed,
        }
    }

    fn umbrella_routes_from(&self, entrance: Entrance) -> Vec<Route> {
        let effort = UmbrellaEffort {
            games_kept: GAMES_KEPT_FOR_AN_UMBRELLA,
            explorations_in_a_round: EXPLORATIONS_FOR_AN_UMBRELLA,
            rounds: self.rounds,
            routes_wanted: self.routes_wanted,
            seed: self.seed,
        };
        find_umbrella_routes(&self.level, entrance, self.wish.as_ref(), effort)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEVEL_OF_TUBERCULOZ: &str =
        "../hammerfest-tas/games/hammerfest-deluxe/src/levels/adventure/level101.lvl";

    #[test]
    fn another_seed_looks_for_other_fights() {
        let level = Level::load(Path::new(LEVEL_OF_TUBERCULOZ)).unwrap();
        let search = Search { level, wish: None, rounds: 1, routes_wanted: 1, seed: 2 };

        assert_eq!(search.effort_of_a_fight().seed, 2);
    }
}
