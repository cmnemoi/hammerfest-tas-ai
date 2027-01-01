//! Looks for ways to leave a level with its umbrella, as soon as it appears.
//!
//! The umbrella always comes at the same time, so nothing is gained by hurrying. Igor goes near its
//! place, stays alive, and enters its cells right on time. What he does meanwhile rolls the dice, which
//! choose the object of the next level: among many ways to wait, some give another umbrella.

use std::collections::HashMap;

use super::history::History;
use super::paths::Paths;
use super::{CHOICES, FIRST_DICE, LARGEST_DICE, Route, in_parallel};
use crate::dice::Dice;
use crate::entrance::Entrance;
use crate::game::{Game, Outcome};
use crate::geometry::Cell;
use crate::gifts::CYCLES_BEFORE_THE_TREASURE;
use crate::keys::Keys;
use crate::level::Level;
use crate::portal::WayOut;
use crate::treasure::{Treasure, treasure_of};

/// Igor must then enter a cell of the umbrella at the right frame.
const FRAMES_OF_THE_LAST_STEPS: usize = 12;
const LONGEST_HOLD: i32 = 8;
/// An umbrella taken later costs time, but may bring luck.
const FRAMES_OF_DELAY: usize = 6;
const EARLIEST_MARGIN: i32 = 250;
/// Paths only tell about how long Igor walks.
const PART_ADDED_TO_THE_WALK: f64 = 0.3;
const GAMES_ALIKE: usize = 2;

#[derive(Clone, Copy, Debug)]
pub struct UmbrellaEffort {
    pub games_kept: usize,
    pub explorations_in_a_round: usize,
    pub rounds: usize,
    pub routes_wanted: usize,
    /// Another seed finds other routes.
    pub seed: u32,
}

/// The umbrella that the next level must hide.
#[derive(Clone, Debug)]
pub struct Wish<'level> {
    pub next_level: &'level Level,
    pub levels_to_skip: Vec<u32>,
}

impl Wish<'_> {
    pub fn comes_true(&self, game: &Game) -> bool {
        treasure_of(self.next_level, game.letters_of_the_next_level(), game.dice())
            .and_then(Treasure::levels_skipped)
            .is_some_and(|levels| self.levels_to_skip.contains(&levels))
    }
}

/// The quickest routes that make the wish come true, one per state of the dice that they leave. There is none
/// if the level hides something else.
pub fn find_umbrella_routes(
    level: &Level,
    entrance: Entrance,
    wish: Option<&Wish>,
    effort: UmbrellaEffort,
) -> Vec<Route> {
    let start = Game::start(level, Entrance { way_out: WayOut::Umbrella, ..entrance });
    let Some(umbrella) = start.place_of_the_umbrella() else { return Vec::new() };
    let paths = Paths::of(level, WayOut::Umbrella, false);
    let frames_before_the_umbrella =
        (CYCLES_BEFORE_THE_TREASURE / entrance.cycles_per_frame).floor() as usize;
    let mut dice = Dice::with_state(FIRST_DICE + effort.seed);
    let mut routes = RoutesByLuck::default();
    for _ in 0..effort.rounds {
        let waits: Vec<Wait> = (0..effort.explorations_in_a_round)
            .map(|_| Wait {
                paths: &paths,
                umbrella: umbrella.cell(),
                frames_before_the_umbrella,
                margin: f64::from(dice.roll(EARLIEST_MARGIN)),
                games_kept: effort.games_kept,
                dice: Dice::with_state(dice.roll(LARGEST_DICE) as u32),
            })
            .collect();
        for (dice, route) in in_parallel(&waits, |wait| wait.explore(&start, wish)) {
            routes.keep(dice, route);
        }
    }
    routes.quickest(effort.routes_wanted)
}

/// The best route for each state in which it leaves the dice.
#[derive(Default)]
struct RoutesByLuck {
    routes: HashMap<u32, Route>,
}

impl RoutesByLuck {
    fn keep(&mut self, dice: u32, route: Route) {
        let best = self.routes.entry(dice).or_insert_with(|| route.clone());
        if route.rank() < best.rank() {
            *best = route;
        }
    }

    fn quickest(self, count: usize) -> Vec<Route> {
        let mut routes: Vec<(u32, Route)> = self.routes.into_iter().collect();
        routes.sort_by_key(|(dice, route)| (route.rank(), *dice));
        routes.into_iter().map(|(_, route)| route).take(count).collect()
    }
}

/// One way to spend the time before the umbrella.
struct Wait<'level> {
    paths: &'level Paths,
    umbrella: Cell,
    frames_before_the_umbrella: usize,
    /// How long before the umbrella Igor should be there.
    margin: f64,
    games_kept: usize,
    dice: Dice,
}

#[derive(Clone)]
struct Attempt<'level> {
    game: Game<'level>,
    history: History,
}

impl Wait<'_> {
    fn explore(&self, start: &Game, wish: Option<&Wish>) -> HashMap<u32, Route> {
        let mut dice = self.dice;
        let mut attempts = vec![Attempt { game: start.clone(), history: History::default() }];
        let mut routes = RoutesByLuck::default();
        let mut frame = 0;
        while !attempts.is_empty() && frame < self.frames_before_the_umbrella + FRAMES_OF_DELAY {
            let frames = self.next_hold(frame, &mut dice);
            let mut going_on = Vec::with_capacity(attempts.len() * CHOICES.len());
            for attempt in &attempts {
                for keys in CHOICES.iter().filter_map(|choice| choice.parse::<Keys>().ok()) {
                    let next = attempt.hold(keys, frames);
                    match next.game.outcome() {
                        Outcome::Playing => going_on.push(next),
                        Outcome::Left if wish.is_none_or(|wish| wish.comes_true(&next.game)) => {
                            let route = Route::ending_like(&next.game, next.history.to_keys());
                            routes.keep(next.game.dice(), route);
                        }
                        _ => {}
                    }
                }
            }
            frame += frames;
            attempts = self.keep_some(going_on, frame, &mut dice);
        }
        routes.routes
    }

    /// The last steps are chosen frame by frame.
    fn next_hold(&self, frame: usize, dice: &mut Dice) -> usize {
        let last_steps = self.frames_before_the_umbrella - FRAMES_OF_THE_LAST_STEPS;
        if frame >= last_steps {
            return 1;
        }
        (1 + dice.roll(LONGEST_HOLD) as usize).min(last_steps - frame)
    }

    /// Those that will be on time are as good as each other: luck chooses among them.
    fn keep_some<'game>(
        &self,
        attempts: Vec<Attempt<'game>>,
        frame: usize,
        dice: &mut Dice,
    ) -> Vec<Attempt<'game>> {
        let frames_left = self.frames_before_the_umbrella as f64 - frame as f64;
        let mut ranked: Vec<(f64, i32, Attempt)> = attempts
            .into_iter()
            .map(|attempt| {
                let way = self.paths.frames_to_walk(attempt.game.igor_position().cell(), self.umbrella);
                let lateness = way * (1.0 + PART_ADDED_TO_THE_WALK) + self.margin - frames_left;
                (lateness.max(0.0), dice.roll(LARGEST_DICE), attempt)
            })
            .collect();
        ranked.sort_by(|(one, luck, _), (other, other_luck, _)| {
            one.total_cmp(other).then_with(|| luck.cmp(other_luck))
        });
        let mut already_kept: HashMap<(Cell, u32), usize> = HashMap::new();
        ranked
            .into_iter()
            .map(|(_, _, attempt)| attempt)
            .filter(|attempt| {
                let state = (attempt.game.igor_position().cell(), attempt.game.dice());
                let alike = already_kept.entry(state).or_default();
                *alike += 1;
                *alike <= GAMES_ALIKE
            })
            .take(self.games_kept)
            .collect()
    }
}

impl<'level> Attempt<'level> {
    fn hold(&self, keys: Keys, frames: usize) -> Attempt<'level> {
        let mut game = self.game.clone();
        let mut frames_held = 0;
        while frames_held < frames && game.outcome() == Outcome::Playing {
            game.play(keys);
            frames_held += 1;
        }
        Attempt { game, history: self.history.then(keys, frames_held) }
    }
}
