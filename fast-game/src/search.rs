//! Looks for quick ways out of a level, from the exact state in which the previous one was left.
//!
//! An exploration plays many games side by side. Every few frames it tries all the keys in each of
//! them, then keeps the most promising ones, taking care to keep games that differ from each other.
//!
//! No guess of what is promising suits every level, so each exploration has its own taste. The
//! first ones start from the entrance, and the next ones from the middle of the best routes. The
//! best routes are then improved frame by frame.

mod archive;
mod boss_fight;
mod deadline;
mod exploration;
mod finishes;
mod foresight;
mod heuristics;
mod history;
mod hunt;
mod luck;
mod one_by_one;
mod order;
mod paths;
mod polish;
mod shortcuts;
mod surf;
mod taste;
mod umbrella;

use std::iter;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::Duration;

use crate::dice::Dice;
use crate::entrance::Entrance;
use crate::game::Game;
use crate::keys::Keys;
use crate::level::Level;
use archive::Archive;
pub use boss_fight::{FightEffort, find_fights};
use deadline::Deadline;
pub use exploration::mission::{Milestone, Mission, MissionEffort, NoPortalOpens};
use exploration::{Exploration, Findings};
pub use finishes::finish_otherwise;
pub use heuristics::Heuristics;
use heuristics::Share;
pub use luck::{LuckEffort, make_a_wish_come_true};
pub use one_by_one::{HuntEffort, Tricks, kill_one_by_one};
pub use order::{KnownOrder, OrderEffort, UnknownOrder, find_order_routes};
use paths::Paths;
pub use shortcuts::{Goal, RecordedLevel, Shortcut, ShortcutEffort, find_shortcuts};
use taste::{Taste, resemblance};
pub use umbrella::{UmbrellaEffort, Wish, find_umbrella_routes};

/// Each jump comes after the same keys without it.
const CHOICES: [&str; 14] = ["-", "L", "R", "U", "LU", "RU", "S", "LS", "RS", "LUS", "RUS", "D", "LD", "RD"];
const FIRST_DICE: u32 = 20_190_610;
const ROLL_FOR_THE_JUMPS: u32 = 0x2545_f491;
const ROLL_FOR_THE_ARCHIVE: u32 = 0x9e37_79b9;
const LARGEST_DICE: i32 = i32::MAX;
const PART_OF_THE_TIME_FOR_EXPLORING: f64 = 0.8;
const IMPROVEMENTS_IN_A_ROW: usize = 100;

#[derive(Clone, Copy, Debug)]
pub struct Effort {
    /// How many games of an exploration go on after each choice.
    pub games_kept: usize,
    pub explorations_in_a_round: usize,
    pub rounds: usize,
    pub longest_route: usize,
    pub improvements_tried: usize,
    pub routes_wanted: usize,
    pub heuristics: Heuristics,
    /// Another seed finds other routes.
    pub seed: u32,
}

/// The keys to hold at each frame to leave a level.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Route {
    pub keys: Vec<Keys>,
    /// The bombs that touched no enemy, or had not exploded yet at the end.
    pub bombs_for_nothing: usize,
}

impl Route {
    pub fn frames(&self) -> usize {
        self.keys.len()
    }

    /// As in `L*3 RU*8 -*1`.
    pub fn holds(&self) -> String {
        let holds = self.keys.chunk_by(|before, after| before == after);
        holds.map(|hold| format!("{}*{}", hold[0], hold.len())).collect::<Vec<_>>().join(" ")
    }

    /// The quickest route is the best one. Among those as quick, a bomb for nothing is a mistake.
    fn rank(&self) -> (usize, usize) {
        (self.frames(), self.bombs_for_nothing)
    }

    fn ending_like(game: &Game, keys: Vec<Keys>) -> Route {
        let still_burning = game.bombs().iter().filter(|bomb| !bomb.is_exploding()).count();
        Route { keys, bombs_for_nothing: game.bombs_for_nothing() + still_burning }
    }
}

/// The quickest routes found, from the quickest one. The same effort always finds the same ones.
pub fn find_routes(level: &Level, entrance: Entrance, effort: Effort) -> Vec<Route> {
    let way_out = entrance.way_out;
    let start = Game::start(level, entrance);
    let paths = [false, true].map(|only_from_the_ground| Paths::of(level, way_out, only_from_the_ground));
    let mut search = Search::starting(&paths, effort);
    for _ in 0..effort.rounds {
        let explorations = search.next_round(Deadline::NEVER);
        search.learn(in_parallel(&explorations, |exploration| [exploration.run(&start)]));
    }
    let changes: Vec<(Route, Dice)> = search
        .routes
        .into_iter()
        .map(|route| (route, Dice::with_state(search.dice.roll(LARGEST_DICE) as u32)))
        .collect();
    let mut improved = in_parallel(&changes, |(route, dice)| {
        [polish::improve(route, &start, &mut dice.clone(), effort.improvements_tried)]
    });
    keep_the_quickest(&mut improved, effort.routes_wanted);
    without_needless_bombs(improved, &start)
}

/// The same search with one thread and a time to compute instead of a number of rounds: it tells
/// which guesses are worth their time.
pub fn find_routes_within(
    computing: Duration,
    level: &Level,
    entrance: Entrance,
    effort: Effort,
) -> Vec<Route> {
    let end = Deadline::after(computing);
    let end_of_the_explorations = Deadline::after(computing.mul_f64(PART_OF_THE_TIME_FOR_EXPLORING));
    let way_out = entrance.way_out;
    let start = Game::start(level, entrance);
    let paths = [false, true].map(|only_from_the_ground| Paths::of(level, way_out, only_from_the_ground));
    let mut search = Search::starting(&paths, effort);
    while !end_of_the_explorations.has_passed() {
        let explorations = search.next_round(end_of_the_explorations);
        search.learn(explorations.iter().map(|exploration| exploration.run(&start)));
    }
    while !search.routes.is_empty() && !end.has_passed() {
        for route in &mut search.routes {
            *route = polish::improve(route, &start, &mut search.dice, IMPROVEMENTS_IN_A_ROW);
        }
    }
    keep_the_quickest(&mut search.routes, effort.routes_wanted);
    without_needless_bombs(search.routes, &start)
}

fn without_needless_bombs(routes: Vec<Route>, start: &Game) -> Vec<Route> {
    let mut cleaned: Vec<Route> =
        routes.into_iter().map(|route| polish::without_needless_bombs(route, start)).collect();
    cleaned.sort_by_key(Route::rank);
    cleaned.dedup();
    cleaned
}

/// What is known so far, and what to explore next.
struct Search<'level> {
    /// With jumps from anywhere, then only from the ground.
    paths: &'level [Paths; 2],
    effort: Effort,
    dice: Dice,
    routes: Vec<Route>,
    archive: Archive,
}

impl<'level> Search<'level> {
    fn starting(paths: &'level [Paths; 2], effort: Effort) -> Search<'level> {
        let dice = Dice::with_state(FIRST_DICE + effort.seed);
        Search { paths, effort, dice, routes: Vec::new(), archive: Archive::default() }
    }

    fn next_round(&mut self, deadline: Deadline) -> Vec<Exploration<'level>> {
        let Effort { heuristics, games_kept, longest_route, explorations_in_a_round, .. } = self.effort;
        (0..explorations_in_a_round)
            .map(|_| Exploration {
                paths: &self.paths[usize::from(self.jumps_only_from_the_ground())],
                taste: Taste::pick(heuristics, &mut self.dice),
                games_kept,
                longest_route: self.routes.first().map_or(longest_route, Route::frames),
                first_keys: self.first_keys(),
                deadline,
                fills_the_archive: self.routes.is_empty() && heuristics.archive != Share::NONE,
                resemblance,
            })
            .collect()
    }

    /// This roll is apart, so that the searches measured before this guess was written stay the same.
    fn jumps_only_from_the_ground(&self) -> bool {
        let mut dice = Dice::with_state(self.dice.state() ^ ROLL_FOR_THE_JUMPS);
        self.effort.heuristics.jumps_from_the_ground.includes(dice.roll(100) + 1)
    }

    fn learn(&mut self, all_findings: impl IntoIterator<Item = Findings>) {
        for Findings { routes, archive } in all_findings {
            self.routes.extend(routes);
            self.archive.learn(archive);
        }
        keep_the_quickest(&mut self.routes, self.effort.routes_wanted);
    }

    fn first_keys(&mut self) -> Vec<Keys> {
        self.beginning_from_the_archive().unwrap_or_else(|| self.beginning_of_a_route())
    }

    /// Once a route is known, its own beginnings are better ones.
    fn beginning_from_the_archive(&mut self) -> Option<Vec<Keys>> {
        let mut dice = Dice::with_state(self.dice.state() ^ ROLL_FOR_THE_ARCHIVE);
        let is_wanted = self.routes.is_empty() && self.effort.heuristics.archive.includes(dice.roll(100) + 1);
        let beginning = is_wanted.then(|| self.archive.pick(&mut dice)).flatten()?;
        self.dice = dice;
        Some(beginning)
    }

    fn beginning_of_a_route(&mut self) -> Vec<Keys> {
        if self.routes.is_empty() {
            return Vec::new();
        }
        let route = &self.routes[self.dice.roll(self.routes.len() as i32) as usize];
        route.keys[..self.dice.roll(route.frames() as i32) as usize].to_vec()
    }
}

fn keep_the_quickest(routes: &mut Vec<Route>, count: usize) {
    routes.sort_by_key(Route::rank);
    routes.dedup();
    routes.truncate(count);
}

fn in_parallel<Input: Sync, Output: Send, Outputs: IntoIterator<Item = Output>>(
    inputs: &[Input],
    work: impl Fn(&Input) -> Outputs + Sync,
) -> Vec<Output> {
    let workers = thread::available_parallelism().map_or(1, usize::from);
    let next = AtomicUsize::new(0);
    let take_the_next_one = || {
        let place = next.fetch_add(1, Ordering::Relaxed);
        inputs.get(place).map(|input| (place, work(input).into_iter().collect::<Vec<Output>>()))
    };
    let mut outputs: Vec<(usize, Vec<Output>)> = thread::scope(|scope| {
        let shares: Vec<_> = (0..workers.min(inputs.len()))
            .map(|_| scope.spawn(|| iter::from_fn(take_the_next_one).collect::<Vec<_>>()))
            .collect();
        shares.into_iter().flat_map(|share| share.join().expect("a worker has crashed")).collect()
    });
    outputs.sort_by_key(|&(place, _)| place);
    outputs.into_iter().flat_map(|(_, output)| output).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::portal::WayOut;
    use std::path::Path;

    const LEVEL_10: &str = "../hammerfest-tas/games/hammerfest-deluxe/src/levels/adventure/level010.lvl";
    const ENTRANCE: &str = "level 10 options nightmare,boost,noeffect igor 70.0 139.0 speed 0.0 0.0 facing 1.0 falling_from 380.0 shield 208.0 cycles 0.8 friction 0.8 dice 1662076203 letters 1 rolls 5 shake 0 0 0";
    const EFFORT: Effort = Effort {
        games_kept: 2,
        explorations_in_a_round: 1,
        rounds: 0,
        longest_route: 20,
        improvements_tried: 0,
        routes_wanted: 1,
        heuristics: Heuristics { archive: Share::ALL, ..Heuristics::NONE },
        seed: 0,
    };

    #[test]
    fn an_exploration_goes_on_from_one_that_failed_until_a_route_is_known() {
        let level = Level::load(Path::new(LEVEL_10)).unwrap();
        let start = Game::start(&level, ENTRANCE.parse().unwrap());
        let paths =
            [false, true].map(|only_from_the_ground| Paths::of(&level, WayOut::Bottom, only_from_the_ground));
        let mut search = Search::starting(&paths, EFFORT);
        let first = search.next_round(Deadline::NEVER);
        search.learn(first.iter().map(|exploration| exploration.run(&start)));

        assert_eq!(first[0].first_keys, []);
        assert_ne!(search.next_round(Deadline::NEVER)[0].first_keys, []);

        search.routes = vec![Route { keys: vec![Keys::default()], bombs_for_nothing: 0 }];
        assert_eq!(search.next_round(Deadline::NEVER)[0].first_keys, []);
    }
}
