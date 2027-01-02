//! Looks for quick ways out of a level, from the exact state in which the previous one was left.
//!
//! An exploration plays many games side by side. Every few frames it tries all the keys in each of
//! them, then keeps the most promising ones, taking care to keep games that differ from each other.
//!
//! No guess of what is promising suits every level, so each exploration has its own taste. The
//! first ones start from the entrance, and the next ones from the middle of the best routes. Many
//! small explorations find more than a few large ones. The best routes are also improved frame by frame.

mod archive;
mod boss_fight;
mod deadline;
mod exploration;
mod finishes;
mod foresight;
mod heuristics;
mod history;
mod hunt;
mod lineages;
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
use lineages::{Lineages, Place};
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
const LARGEST_DICE: i32 = i32::MAX;
/// Each size gets about as much time as the others: see `games_kept`.
const MOST_GAMES_KEPT: usize = 64;
const FEWEST_GAMES_KEPT: usize = 2;
const FEWEST_GAMES_KEPT_FROM_THE_ENTRANCE: usize = 4;
/// Longer holds than in a fight: the routes are as good, and the explorations are quicker.
const SHORTEST_HOLD: i32 = 6;
const LONGEST_HOLD: i32 = 16;
/// Out of 100 tasks, once a route is known. The other ones go on from the middle of a route.
const NEW_BEGINNINGS: i32 = 5;
const POLISHINGS: i32 = 5;
const IMPROVEMENTS_IN_A_ROW: usize = 200;
/// A new lineage is worth it even if it is slow at first.
const SLOWNESS_OF_A_NEW_LINEAGE: usize = 2;

#[derive(Clone, Copy, Debug)]
pub struct Effort {
    /// They are chosen before any of them is over.
    pub tasks_in_a_round: usize,
    pub rounds: usize,
    pub longest_route: usize,
    /// On each of the best routes, at the end.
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
    let start = Game::start(level, entrance);
    let paths = all_paths(level, entrance);
    let mut search = Search::starting(&paths, effort);
    for _ in 0..effort.rounds {
        let tasks = search.next_round(Deadline::NEVER);
        search.learn(in_parallel(&tasks, |task| [task.carry_out(&start)]));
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
    let start = Game::start(level, entrance);
    let paths = all_paths(level, entrance);
    let mut search = Search::starting(&paths, effort);
    while !end.has_passed() {
        let tasks = search.next_round(end);
        search.learn(
            tasks.iter().take_while(|_| !end.has_passed()).map(|task| task.carry_out(&start)).collect(),
        );
    }
    without_needless_bombs(search.routes, &start)
}

/// With jumps from anywhere, then only from the ground.
fn all_paths(level: &Level, entrance: Entrance) -> [Paths; 2] {
    [false, true].map(|only_from_the_ground| Paths::of(level, entrance.way_out, only_from_the_ground))
}

fn without_needless_bombs(routes: Vec<Route>, start: &Game) -> Vec<Route> {
    let mut cleaned: Vec<Route> =
        routes.into_iter().map(|route| polish::without_needless_bombs(route, start)).collect();
    cleaned.sort_by_key(Route::rank);
    cleaned.dedup();
    cleaned
}

/// What is known so far, and what to do next.
struct Search<'level> {
    /// With jumps from anywhere, then only from the ground.
    paths: &'level [Paths; 2],
    effort: Effort,
    dice: Dice,
    lineages: Lineages,
    /// The quickest ones, even when they look like each other.
    routes: Vec<Route>,
    archive: Archive,
}

enum Task<'level> {
    Begin(Exploration<'level>),
    GoOn { lineage: Place, exploration: Exploration<'level> },
    Polish { lineage: Place, route: Route, dice: Dice },
}

struct Discovery {
    /// Nothing for a new beginning.
    lineage: Option<Place>,
    findings: Findings,
}

impl Task<'_> {
    fn carry_out(&self, start: &Game) -> Discovery {
        match self {
            Task::Begin(exploration) => Discovery { lineage: None, findings: exploration.run(start) },
            Task::GoOn { lineage, exploration } => {
                Discovery { lineage: Some(*lineage), findings: exploration.run(start) }
            }
            Task::Polish { lineage, route, dice } => {
                let improved = polish::improve(route, start, &mut dice.clone(), IMPROVEMENTS_IN_A_ROW);
                let findings = Findings { routes: vec![improved], archive: Archive::default() };
                Discovery { lineage: Some(*lineage), findings }
            }
        }
    }
}

impl<'level> Search<'level> {
    fn starting(paths: &'level [Paths; 2], effort: Effort) -> Search<'level> {
        Search {
            paths,
            effort,
            dice: Dice::with_state(FIRST_DICE + effort.seed),
            lineages: Lineages::default(),
            routes: Vec::new(),
            archive: Archive::default(),
        }
    }

    fn next_round(&mut self, deadline: Deadline) -> Vec<Task<'level>> {
        (0..self.effort.tasks_in_a_round).map(|_| self.next_task(deadline)).collect()
    }

    fn next_task(&mut self, deadline: Deadline) -> Task<'level> {
        let drawn = self.dice.roll(100);
        let chosen = self.lineages.choose(&mut self.dice).map(|(lineage, route)| (lineage, route.clone()));
        let Some((lineage, route)) = chosen.filter(|_| drawn >= NEW_BEGINNINGS) else {
            return Task::Begin(self.new_beginning(deadline));
        };
        if drawn < NEW_BEGINNINGS + POLISHINGS {
            let dice = self.other_dice();
            return Task::Polish { lineage, route, dice };
        }
        let beginning = route.keys[..self.dice.roll(route.frames() as i32) as usize].to_vec();
        let games_kept = self.games_kept();
        Task::GoOn { lineage, exploration: self.explore(beginning, games_kept, route.frames(), deadline) }
    }

    fn new_beginning(&mut self, deadline: Deadline) -> Exploration<'level> {
        let longest_route = self.lineages.quickest().map_or(self.effort.longest_route, |route| {
            self.effort.longest_route.min(SLOWNESS_OF_A_NEW_LINEAGE * route.frames())
        });
        let first_keys = self.beginning_from_the_archive().unwrap_or_default();
        let games_kept = self.games_kept().max(FEWEST_GAMES_KEPT_FROM_THE_ENTRANCE);
        Exploration {
            fills_the_archive: self.lineages.is_empty() && self.effort.heuristics.archive != Share::NONE,
            ..self.explore(first_keys, games_kept, longest_route, deadline)
        }
    }

    fn explore(
        &mut self,
        first_keys: Vec<Keys>,
        games_kept: usize,
        longest_route: usize,
        deadline: Deadline,
    ) -> Exploration<'level> {
        let frames_between_choices = SHORTEST_HOLD + self.dice.roll(LONGEST_HOLD - SHORTEST_HOLD + 1);
        Exploration {
            paths: &self.paths[usize::from(self.jumps_only_from_the_ground())],
            taste: Taste::pick(self.effort.heuristics, &mut self.dice)
                .choosing_every(frames_between_choices as usize),
            games_kept,
            longest_route,
            first_keys,
            deadline,
            fills_the_archive: false,
            coin: Some(self.other_dice()),
            resemblance,
        }
    }

    /// Keeping twice as many games takes twice the time, so it happens half as often.
    fn games_kept(&mut self) -> usize {
        let sizes_weighted = (MOST_GAMES_KEPT / FEWEST_GAMES_KEPT * 2) as i32;
        let drawn = 1 + self.dice.roll(sizes_weighted - 1);
        MOST_GAMES_KEPT >> drawn.ilog2()
    }

    fn other_dice(&mut self) -> Dice {
        Dice::with_state(self.dice.roll(LARGEST_DICE) as u32)
    }

    fn jumps_only_from_the_ground(&mut self) -> bool {
        self.effort.heuristics.jumps_from_the_ground.includes(self.dice.roll(100) + 1)
    }

    fn learn(&mut self, discoveries: Vec<Discovery>) {
        let mut best_of_each = Vec::with_capacity(discoveries.len());
        for Discovery { lineage, findings: Findings { routes, archive } } in discoveries {
            best_of_each
                .extend(routes.iter().min_by_key(|route| route.rank()).map(|best| (lineage, best.clone())));
            self.routes.extend(routes);
            self.archive.learn(archive);
        }
        self.lineages.learn(best_of_each);
        keep_the_quickest(&mut self.routes, self.effort.routes_wanted);
    }

    /// Once a route is known, its own beginnings are better ones.
    fn beginning_from_the_archive(&mut self) -> Option<Vec<Keys>> {
        let is_wanted = self.effort.heuristics.archive.includes(self.dice.roll(100) + 1);
        if is_wanted && self.lineages.is_empty() { self.archive.pick(&mut self.dice) } else { None }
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
    use std::path::Path;

    const LEVEL_10: &str = "../hammerfest-tas/games/hammerfest-deluxe/src/levels/adventure/level010.lvl";
    const ENTRANCE: &str = "level 10 options nightmare,boost,noeffect igor 70.0 139.0 speed 0.0 0.0 facing 1.0 falling_from 380.0 shield 208.0 cycles 0.8 friction 0.8 dice 1662076203 letters 1 rolls 5 shake 0 0 0";
    const EFFORT: Effort = Effort {
        tasks_in_a_round: 1,
        rounds: 0,
        longest_route: 20,
        improvements_tried: 0,
        routes_wanted: 1,
        heuristics: Heuristics { archive: Share::ALL, ..Heuristics::NONE },
        seed: 0,
    };

    fn first_keys(tasks: &[Task]) -> Vec<Keys> {
        match &tasks[0] {
            Task::Begin(exploration) | Task::GoOn { exploration, .. } => exploration.first_keys.clone(),
            Task::Polish { .. } => panic!("there is no route to polish yet"),
        }
    }

    #[test]
    fn an_exploration_goes_on_from_one_that_failed_until_a_route_is_known() {
        let level = Level::load(Path::new(LEVEL_10)).unwrap();
        let entrance = ENTRANCE.parse().unwrap();
        let start = Game::start(&level, entrance);
        let paths = all_paths(&level, entrance);
        let mut search = Search::starting(&paths, EFFORT);
        let first = search.next_round(Deadline::NEVER);
        search.learn(first.iter().map(|task| task.carry_out(&start)).collect());

        assert_eq!(first_keys(&first), []);
        assert_ne!(first_keys(&search.next_round(Deadline::NEVER)), []);

        search.lineages.learn([(None, Route { keys: vec![Keys::default()], bombs_for_nothing: 0 })]);
        assert_eq!(search.beginning_from_the_archive(), None);
    }

    #[test]
    fn a_known_route_does_not_prevent_new_beginnings() {
        let level = Level::load(Path::new(LEVEL_10)).unwrap();
        let paths = all_paths(&level, ENTRANCE.parse().unwrap());
        let mut search = Search::starting(&paths, Effort { tasks_in_a_round: 1000, ..EFFORT });
        search.lineages.learn([(None, Route { keys: vec![Keys::default(); 10], bombs_for_nothing: 0 })]);

        let tasks = search.next_round(Deadline::NEVER);

        let count = |is_wanted: fn(&Task) -> bool| tasks.iter().filter(|task| is_wanted(task)).count();
        assert!((20..100).contains(&count(|task| matches!(task, Task::Begin(_)))));
        assert!((20..100).contains(&count(|task| matches!(task, Task::Polish { .. }))));
    }

    #[test]
    fn each_size_of_exploration_keeps_about_as_many_games_as_the_others_in_all() {
        let level = Level::load(Path::new(LEVEL_10)).unwrap();
        let paths = all_paths(&level, ENTRANCE.parse().unwrap());
        let mut search = Search::starting(&paths, EFFORT);
        let sizes: Vec<usize> = (0..6400).map(|_| search.games_kept()).collect();

        for size in [2, 4, 8, 16, 32, 64] {
            let games: usize = sizes.iter().filter(|&&other| other == size).sum();
            assert!((3200..12_800).contains(&games), "{games} games in the explorations of {size}");
        }
    }
}
