//! Looks for quick ways out of a level, from the exact state in which the previous one was left.
//!
//! An exploration plays many games side by side. Every few frames it tries all the keys in each of
//! them, then keeps the most promising ones, taking care to keep games that differ from each other.
//!
//! No guess of what is promising suits every level, so each exploration has its own taste. The
//! first ones start from the entrance, and the next ones from the middle of the best routes. The
//! best routes are then improved frame by frame.

mod exploration;
mod paths;
mod polish;
mod taste;

use std::thread;

use crate::dice::Dice;
use crate::entrance::Entrance;
use crate::game::Game;
use crate::keys::Keys;
use crate::level::Level;
use exploration::Exploration;
use paths::Paths;
use taste::Taste;

const CHOICES: [&str; 14] = ["-", "L", "R", "U", "LU", "RU", "S", "LS", "RS", "LUS", "RUS", "D", "LD", "RD"];
const FIRST_DICE: u32 = 20_190_610;
const LARGEST_DICE: i32 = i32::MAX;

#[derive(Clone, Copy, Debug)]
pub struct Effort {
    /// How many games of an exploration go on after each choice.
    pub games_kept: usize,
    pub explorations_in_a_round: usize,
    pub rounds: usize,
    pub longest_route: usize,
    pub improvements_tried: usize,
    pub routes_wanted: usize,
}

/// The keys to hold at each frame to leave a level.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Route {
    pub keys: Vec<Keys>,
}

impl Route {
    pub fn frames(&self) -> usize {
        self.keys.len()
    }
}

/// The quickest routes found, from the quickest one. The same effort always finds the same ones.
pub fn find_routes(level: &Level, entrance: Entrance, effort: Effort) -> Vec<Route> {
    let start = Game::start(level, entrance);
    let paths = Paths::of(level);
    let mut dice = Dice::with_state(FIRST_DICE);
    let mut routes: Vec<Route> = Vec::new();
    for _ in 0..effort.rounds {
        let explorations: Vec<Exploration> = (0..effort.explorations_in_a_round)
            .map(|_| Exploration {
                paths: &paths,
                taste: Taste::pick(&mut dice),
                games_kept: effort.games_kept,
                longest_route: routes.first().map_or(effort.longest_route, Route::frames),
                first_keys: beginning_of_a_route(&routes, &mut dice),
            })
            .collect();
        routes.extend(in_parallel(&explorations, |exploration| exploration.run(&start)));
        keep_the_quickest(&mut routes, effort.routes_wanted);
    }
    let changes: Vec<(Route, Dice)> =
        routes.into_iter().map(|route| (route, Dice::with_state(dice.roll(LARGEST_DICE) as u32))).collect();
    let mut improved = in_parallel(&changes, |(route, dice)| {
        [polish::improve(route, &start, *dice, effort.improvements_tried)]
    });
    keep_the_quickest(&mut improved, effort.routes_wanted);
    improved
}

fn beginning_of_a_route(routes: &[Route], dice: &mut Dice) -> Vec<Keys> {
    if routes.is_empty() {
        return Vec::new();
    }
    let route = &routes[dice.roll(routes.len() as i32) as usize];
    route.keys[..dice.roll(route.frames() as i32) as usize].to_vec()
}

fn keep_the_quickest(routes: &mut Vec<Route>, count: usize) {
    routes.sort_by_key(Route::frames);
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
