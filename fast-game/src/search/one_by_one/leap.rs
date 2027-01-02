//! A flight to a far ledge, for which Igor must drop each bomb in the air at the right moment.
//!
//! `Footsteps` moves by several frames at a time, and misses it by a hair. Here each frame counts, and the
//! games that go on are those that may still land: a bomb lifts Igor, but he only gets it back once it has
//! exploded.

use std::collections::{HashSet, VecDeque};
use std::sync::atomic::{AtomicUsize, Ordering};

use super::footsteps::has_all_his_bombs;
use crate::game::{Game, Outcome};
use crate::geometry::{CELL_SIZE, Cell};
use crate::keys::Keys;
use crate::search::in_parallel;
use crate::search::paths::index_of;

const MOVES_ON_THE_GROUND: [&str; 5] = ["-", "L", "R", "LU", "RU"];
const MOVES_IN_THE_AIR: [&str; 6] = ["-", "L", "R", "S", "LS", "RS"];
const SMALL_STEPS: [&str; 3] = ["-", "L", "R"];
const STARTS_TRIED: usize = 4;
const LONGEST_WAIT: usize = 150;
const MOST_FRAMES_OF_SMALL_STEPS: usize = 24;
/// In pixels.
const TOLERANCE: f64 = 0.1;
const SLOWEST_STEP: f64 = 0.05;
const GAMES_KEPT: usize = 8000;
const LONGEST_FLIGHT: usize = 120;
const MOST_BOMBS: f64 = 3.0;
const PIXELS_PER_FRAME: f64 = 3.44;
const PIXELS_OF_FALL_PER_FRAME: f64 = 4.0;
const FRAMES_TO_TURN_THE_SPEED_OF_A_FALL: f64 = 1.5;
const FRAMES_GIVEN_BY_A_LIFT: f64 = 10.0;
const CYCLES_PER_FRAME: f64 = 0.8;
/// A bomb that comes back too late is not lost, if Igor can wait for it on the ground.
const WEIGHT_OF_A_LATE_BOMB: f64 = 0.3;
/// Lower than that, no bomb brings him back to the height of the ledge.
const DEEPEST_FALL_UNDER_THE_LEDGE: f64 = 40.0;

#[derive(Clone, Debug)]
pub struct Leap {
    pub takeoff: Cell,
    pub landing: Cell,
    /// Exactly where Igor must stand before he plays the keys.
    start: f64,
    keys: Vec<Keys>,
}

impl Leap {
    /// The leap from the first of these games, in which Igor stands still, from which somebody can fly there.
    pub fn learn(starts: &[Game], landing: Cell, ways_beside_it: &[Option<u32>]) -> Option<Leap> {
        let flight = Flight { landing, ways_beside_it };
        let first_success = AtomicUsize::new(usize::MAX);
        let ranks: Vec<usize> = (0..starts.len()).collect();
        let found = in_parallel(&ranks, |&rank| {
            let is_useless = || first_success.load(Ordering::Relaxed) < rank;
            let keys = flight.find(&starts[rank], is_useless)?;
            first_success.fetch_min(rank, Ordering::Relaxed);
            let start = starts[rank].igor_position();
            Some(Leap { takeoff: start.cell(), landing, start: start.x, keys })
        });
        found.into_iter().next()
    }

    pub fn can_start(&self, game: &Game) -> bool {
        game.igor_stands() && game.igor_position().cell() == self.takeoff && has_all_his_bombs(game)
    }

    /// Igor first takes small steps to stand exactly where he must. Nothing if an enemy is on the way.
    pub fn leap_from<'level>(&self, game: &Game<'level>) -> Option<(Game<'level>, Vec<Keys>)> {
        SmallSteps::from(game.clone())
            .filter(|(game, _)| (game.igor_position().x - self.start).abs() < TOLERANCE)
            .take(STARTS_TRIED)
            .find_map(|(game, steps)| {
                let (landed, keys) = self.wait_then_fly_from(&game)?;
                Some((landed, [steps, keys].concat()))
            })
    }

    /// Igor waits until nobody is on his way.
    fn wait_then_fly_from<'level>(&self, game: &Game<'level>) -> Option<(Game<'level>, Vec<Keys>)> {
        let mut waiting = game.clone();
        for frames in 0..LONGEST_WAIT {
            let has_landed = |game: &Game| game.igor_stands() && game.igor_position().cell() == self.landing;
            if let Some(landed) = self.fly_from(&waiting).filter(has_landed) {
                return Some((landed, [vec![Keys::default(); frames], self.keys.clone()].concat()));
            }
            waiting.play(Keys::default());
            if waiting.outcome() != Outcome::Playing {
                break;
            }
        }
        None
    }

    fn fly_from<'level>(&self, game: &Game<'level>) -> Option<Game<'level>> {
        let mut game = game.clone();
        for &keys in &self.keys {
            game.play(keys);
            if game.outcome() != Outcome::Playing {
                return None;
            }
        }
        Some(game)
    }
}

/// The places where Igor can stand still around a takeoff. A leap may succeed from some of them only.
pub fn places_to_start_from<'level>(takeoff: &Game<'level>) -> Vec<Game<'level>> {
    let mut known = HashSet::new();
    SmallSteps::from(takeoff.without_enemies())
        .map(|(game, _)| game)
        .filter(|game| known.insert(game.igor_position().x.round() as i32))
        .collect()
}

/// All the ways to stand still in the same cell with a few small steps, the quickest first.
struct SmallSteps<'level> {
    to_go_on: VecDeque<(Game<'level>, Vec<Keys>)>,
    known: HashSet<[i32; 2]>,
}

impl<'level> SmallSteps<'level> {
    fn from(start: Game<'level>) -> SmallSteps<'level> {
        SmallSteps { to_go_on: VecDeque::from([(start, Vec::new())]), known: HashSet::new() }
    }
}

impl<'level> Iterator for SmallSteps<'level> {
    type Item = (Game<'level>, Vec<Keys>);

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            let (game, keys) = self.to_go_on.pop_front()?;
            if keys.len() < MOST_FRAMES_OF_SMALL_STEPS {
                for next_keys in SMALL_STEPS.iter().filter_map(|keys| keys.parse().ok()) {
                    let mut next = game.clone();
                    next.play(next_keys);
                    let (igor, speed) = (next.igor_position(), next.igor_velocity());
                    let state = [igor.x / (TOLERANCE / 2.0), speed.x / SLOWEST_STEP]
                        .map(|value| value.round() as i32);
                    let has_stayed = next.igor_stands() && igor.cell() == game.igor_position().cell();
                    if has_stayed && self.known.insert(state) {
                        self.to_go_on.push_back((next, [&keys[..], &[next_keys]].concat()));
                    }
                }
            }
            if game.igor_velocity().x.abs() < SLOWEST_STEP {
                return Some((game, keys));
            }
        }
    }
}

struct Flight<'ways> {
    landing: Cell,
    /// For each cell, how long Igor takes to come beside the landing.
    ways_beside_it: &'ways [Option<u32>],
}

impl Flight<'_> {
    fn find(&self, takeoff: &Game, is_useless: impl Fn() -> bool) -> Option<Vec<Keys>> {
        let mut steps: Vec<(usize, Keys)> = Vec::new();
        let mut flights = vec![(takeoff.clone(), None)];
        let mut known = HashSet::new();
        for _ in (0..LONGEST_FLIGHT).take_while(|_| !is_useless()) {
            let mut next_flights = Vec::new();
            for (game, last_step) in &flights {
                for keys in moves_from(game) {
                    let mut next = game.clone();
                    next.play(keys);
                    if next.outcome() != Outcome::Playing {
                        continue;
                    }
                    if next.igor_stands() && next.igor_position().cell() == self.landing {
                        return Some(keys_until(*last_step, keys, &steps));
                    }
                    let Some(frames) =
                        self.frames_missing(&next).filter(|_| known.insert(precise_state(&next, keys)))
                    else {
                        continue;
                    };
                    next_flights.push((frames, next, *last_step, keys));
                }
            }
            next_flights.sort_by(|(frames, ..), (others, ..)| frames.total_cmp(others));
            next_flights.truncate(GAMES_KEPT);
            flights = next_flights
                .into_iter()
                .map(|(_, game, last_step, keys)| {
                    steps.push((last_step.unwrap_or(usize::MAX), keys));
                    (game, Some(steps.len() - 1))
                })
                .collect();
        }
        None
    }

    /// How much longer the way is than what Igor can fly. Nothing when he cannot land there any more.
    fn frames_missing(&self, game: &Game) -> Option<f64> {
        let (igor, speed) = (game.igor_position(), game.igor_velocity());
        let bottom = f64::from(self.landing.row + 1) * CELL_SIZE + CELL_SIZE / 2.0;
        let way = self.ways_beside_it[index_of(igor.cell())]
            .filter(|_| igor.y < bottom + DEEPEST_FALL_UNDER_THE_LEDGE)?;
        let left_edge = f64::from(self.landing.column) * CELL_SIZE;
        let distance = (left_edge - igor.x).max(igor.x - left_edge - CELL_SIZE).max(0.0);
        let walk = (distance / PIXELS_PER_FRAME).max(f64::from(way));
        let fall =
            (bottom - igor.y - speed.y * FRAMES_TO_TURN_THE_SPEED_OF_A_FALL) / PIXELS_OF_FALL_PER_FRAME;
        let lifts = MOST_BOMBS - game.bombs_of_igor().filter(|bomb| !bomb.is_exploding()).count() as f64;
        let late_bombs: f64 =
            game.bombs_of_igor().map(|bomb| (bomb.fuse_left() / CYCLES_PER_FRAME - walk).max(0.0)).sum();
        Some(walk - fall - lifts * FRAMES_GIVEN_BY_A_LIFT + late_bombs * WEIGHT_OF_A_LATE_BOMB)
    }
}

fn moves_from(game: &Game) -> Vec<Keys> {
    let moves = if game.igor_stands() { &MOVES_ON_THE_GROUND[..] } else { &MOVES_IN_THE_AIR[..] };
    moves.iter().filter_map(|keys| keys.parse().ok()).collect()
}

fn keys_until(last_step: Option<usize>, last_keys: Keys, steps: &[(usize, Keys)]) -> Vec<Keys> {
    let mut all_keys = vec![last_keys];
    let mut step = last_step;
    while let Some(&(before, keys)) = step.and_then(|step| steps.get(step)) {
        all_keys.push(keys);
        step = Some(before);
    }
    all_keys.reverse();
    all_keys
}

/// A difference of two pixels makes Igor land or not.
fn precise_state(game: &Game, keys: Keys) -> [i32; 6] {
    let (igor, speed) = (game.igor_position(), game.igor_velocity());
    let fuses = game.bombs_of_igor().fold(0, |fuses, bomb| fuses * 20 + 1 + (bomb.fuse_left() / 4.0) as i32);
    [
        (igor.x / 1.7) as i32,
        (igor.y / 1.5) as i32,
        (speed.y * 2.0) as i32,
        fuses,
        i32::from(keys.bomb),
        i32::from(game.igor_is_disarmed()),
    ]
}
