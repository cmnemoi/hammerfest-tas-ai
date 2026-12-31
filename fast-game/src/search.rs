//! Looks for quick ways out of a level, from the exact state in which the previous one was left.
//!
//! An exploration plays many games side by side. Every few frames it tries all the keys in each of
//! them, then keeps the most promising ones, taking care to keep games that differ from each other.
//!
//! No guess of what is promising suits every level, so each exploration has its own taste. The
//! first ones start from the entrance, and the next ones from the middle of the best routes. The
//! best routes are then improved frame by frame.

mod deadline;
mod exploration;
mod foresight;
mod heuristics;
mod paths;
mod polish;
mod surf;
mod taste;

use std::thread;
use std::time::Duration;

use crate::dice::Dice;
use crate::entrance::Entrance;
use crate::game::Game;
use crate::keys::Keys;
use crate::level::Level;
use deadline::Deadline;
use exploration::{Beginning, Exploration, Explored};
pub use heuristics::Heuristics;
use paths::Paths;
use taste::Taste;

const CHOICES: [&str; 14] = ["-", "L", "R", "U", "LU", "RU", "S", "LS", "RS", "LUS", "RUS", "D", "LD", "RD"];
const FIRST_DICE: u32 = 20_190_610;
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
    let start = Game::start(level, entrance);
    let paths = Paths::of(level);
    let mut search = Search::starting(&paths, effort);
    for _ in 0..effort.rounds {
        let explorations = search.next_round(Deadline::NEVER);
        search.learn(in_parallel(&explorations, |exploration| [exploration.run(&start)]));
    }
    let refuses_bombs = search.refuses_bombs();
    let changes: Vec<(Route, Dice)> = search
        .routes
        .into_iter()
        .map(|route| (route, Dice::with_state(search.dice.roll(LARGEST_DICE) as u32)))
        .collect();
    let mut improved = in_parallel(&changes, |(route, dice)| {
        [polish::improve(route, &start, &mut dice.clone(), effort.improvements_tried, refuses_bombs)]
    });
    keep_the_quickest(&mut improved, effort.routes_wanted);
    improved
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
    let start = Game::start(level, entrance);
    let paths = Paths::of(level);
    let mut search = Search::starting(&paths, effort);
    while !end_of_the_explorations.has_passed() {
        let explorations = search.next_round(end_of_the_explorations);
        search.learn(explorations.iter().map(|exploration| exploration.run(&start)));
    }
    let refuses_bombs = search.refuses_bombs();
    while !search.routes.is_empty() && !end.has_passed() {
        for route in &mut search.routes {
            *route = polish::improve(route, &start, &mut search.dice, IMPROVEMENTS_IN_A_ROW, refuses_bombs);
        }
    }
    keep_the_quickest(&mut search.routes, effort.routes_wanted);
    search.routes
}

/// What is known so far, and what to explore next.
struct Search<'level> {
    paths: &'level Paths,
    effort: Effort,
    dice: Dice,
    routes: Vec<Route>,
    beginnings: Vec<Beginning>,
}

impl<'level> Search<'level> {
    fn starting(paths: &'level Paths, effort: Effort) -> Search<'level> {
        let dice = Dice::with_state(FIRST_DICE + effort.seed);
        Search { paths, effort, dice, routes: Vec::new(), beginnings: Vec::new() }
    }

    fn next_round(&mut self, deadline: Deadline) -> Vec<Exploration<'level>> {
        let Effort { heuristics, games_kept, longest_route, explorations_in_a_round, .. } = self.effort;
        (0..explorations_in_a_round)
            .map(|_| Exploration {
                paths: self.paths,
                taste: Taste::pick(heuristics, &mut self.dice),
                judge: Taste::average(heuristics),
                games_kept,
                longest_route: self.routes.first().map_or(longest_route, Route::frames),
                first_keys: self.beginning_of_a_good_game(),
                deadline,
            })
            .collect()
    }

    fn learn(&mut self, explored: impl IntoIterator<Item = Explored>) {
        for Explored { routes, furthest } in explored {
            self.routes.extend(routes);
            self.beginnings.push(furthest);
        }
        self.beginnings.sort_by(|one, other| one.frames_to_go.total_cmp(&other.frames_to_go));
        self.beginnings.truncate(self.effort.routes_wanted);
        keep_the_quickest(&mut self.routes, self.effort.routes_wanted);
    }

    fn beginning_of_a_good_game(&mut self) -> Vec<Keys> {
        let goes_on = self.effort.heuristics.unfinished_games.includes(self.dice.roll(100) + 1);
        let games: Vec<&[Keys]> = if !self.routes.is_empty() {
            self.routes.iter().map(|route| &route.keys[..]).collect()
        } else if goes_on {
            self.beginnings.iter().map(|beginning| &beginning.keys[..]).collect()
        } else {
            Vec::new()
        };
        if games.is_empty() {
            return Vec::new();
        }
        let keys = games[self.dice.roll(games.len() as i32) as usize];
        keys[..self.dice.roll(keys.len() as i32 + 1) as usize].to_vec()
    }

    fn refuses_bombs(&mut self) -> bool {
        self.effort.heuristics.fewer_bombs.includes(self.dice.roll(100) + 1)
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
    let share = inputs.len().div_ceil(workers).max(1);
    let work = &work;
    thread::scope(|scope| {
        let shares: Vec<_> = inputs
            .chunks(share)
            .map(|inputs| scope.spawn(move || inputs.iter().flat_map(work).collect::<Vec<_>>()))
            .collect();
        shares.into_iter().flat_map(|share| share.join().expect("a worker has crashed")).collect()
    })
}
