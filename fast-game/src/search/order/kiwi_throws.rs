//! How to do the order 82.2: the kiwi, frozen, is thrown several times above the hole at the bottom. She knocks
//! the litchis that jump over it: they fall with their shell. The first two fall one after the other, then the
//! kiwi falls, before the last two that she has just knocked.
//!
//! With `strawberry_throw`, this is the only part of the search that knows a level.

use std::iter::repeat_n;

use super::deaths::Deaths;
use super::evolution::{Attempt, Evolution, Peak, pick, random_keys};
use super::in_every_search;
use crate::dice::Dice;
use crate::enemy::{Condition, Enemy};
use crate::game::{Game, Outcome};
use crate::geometry::Position;
use crate::keys::Keys;

const KIWI: usize = 2;
const LAST_LITCHIS: [usize; 2] = [3, 4];
const ENEMIES: usize = 5;
const THROWS: usize = 3;

const BOTTOM: f64 = 402.0;
const NEAR_THE_BOTTOM: f64 = 362.0;
const HOLE: (f64, f64) = (180.0, 220.0);

const FAR_FROM_THE_KIWI: f64 = 150.0;
const MERIT_OF_THE_ICE: f64 = 20.0;
const SHARE_OF_SLOW_ICE: f64 = 0.4;
const SHARE_ABOVE_THE_BOTTOM: f64 = 0.4;
const MERIT_OF_A_DEATH_IN_ORDER: f64 = 2000.0;
const COST_OF_A_FRAME: f64 = 2.0;
const PROMISE_OF_A_KNOCK: usize = 3;
const MERIT_OF_A_KNOCK_ABOVE: f64 = 90.0;
const MERIT_OF_A_KNOCK_AT_THE_BOTTOM: f64 = 300.0;

const THROW: Evolution =
    Evolution { population: 40, patience: 1_000, longest: 300, frames_after_the_peak: 150 };

#[derive(Clone, Debug)]
struct KiwiThrow<'level> {
    game: Game<'level>,
    deaths: Deaths,
    deaths_before: usize,
    frames: usize,
    best_approach: f64,
    best_knock: f64,
    is_over: bool,
    peak: Peak,
}

impl<'level> KiwiThrow<'level> {
    fn from(game: Game<'level>, deaths: Deaths) -> KiwiThrow<'level> {
        KiwiThrow {
            deaths_before: deaths.count(),
            game,
            deaths,
            frames: 0,
            best_approach: 0.0,
            best_knock: 0.0,
            is_over: false,
            peak: Peak::NONE,
        }
    }

    fn deaths_in_order(&self) -> usize {
        if self.deaths.are_in_order() { self.deaths.count() } else { 0 }
    }

    fn is_done(&self) -> bool {
        self.deaths_in_order() == ENEMIES
    }

    /// Nobody can be knocked any more once the kiwi is dead.
    fn has_lost_the_last_litchis(&self) -> bool {
        let died = self.deaths.count();
        died > KIWI && self.game.enemies()[died..].iter().any(|litchi| !is_knocked(litchi))
    }

    fn look_at_the_ice(&mut self) {
        let enemies = self.game.enemies();
        let litchis: Vec<&Enemy> =
            litchis_to_knock(self.deaths.count()).iter().map(|&number| &enemies[number]).collect();
        let approach = litchis.iter().map(|litchi| merit_of_the_approach(&enemies[KIWI], litchi));
        self.best_approach = approach.fold(self.best_approach, f64::max);
        self.best_knock = self.best_knock.max(litchis.into_iter().map(merit_of_the_knock).sum());
    }

    fn merit(&self) -> f64 {
        let deaths = self.deaths.count();
        let haste = if deaths > self.deaths_before { COST_OF_A_FRAME * self.frames as f64 } else { 0.0 };
        MERIT_OF_A_DEATH_IN_ORDER * deaths as f64 + self.best_approach + self.best_knock - haste
    }
}

impl Attempt for KiwiThrow<'_> {
    fn play(&mut self, keys: Keys) {
        self.game.play(keys);
        self.frames += 1;
        let deaths_so_far = self.deaths.count();
        self.deaths.look_at(&self.game);
        if self.deaths.count() > deaths_so_far {
            (self.best_approach, self.best_knock) = (0.0, 0.0);
        }
        let is_lost = self.game.outcome() != Outcome::Playing && !self.is_done();
        let goes_back_to_its_beginning = has_lost_a_shell(&self.game) || !self.deaths.are_in_order();
        if is_lost || goes_back_to_its_beginning || self.has_lost_the_last_litchis() {
            self.is_over = true;
            return;
        }
        self.look_at_the_ice();
        self.peak.rise_to(self.merit(), self.frames);
        self.is_over = self.is_done();
    }

    fn is_over(&self) -> bool {
        self.is_over
    }

    fn peak(&self) -> Peak {
        self.peak
    }

    fn promise(&self) -> usize {
        let knocks_without_a_death =
            self.deaths_in_order() <= self.deaths_before && self.best_knock > MERIT_OF_A_KNOCK_AT_THE_BOTTOM;
        if knocks_without_a_death { PROMISE_OF_A_KNOCK } else { 1 }
    }
}

fn litchis_to_knock(deaths: usize) -> &'static [usize] {
    match deaths {
        0 => &[0],
        1 => &[1],
        _ => &LAST_LITCHIS,
    }
}

fn has_lost_a_shell(game: &Game) -> bool {
    game.enemies().iter().any(|enemy| enemy.child().is_some())
}

fn is_knocked(enemy: &Enemy) -> bool {
    matches!(enemy.condition(), Condition::Knocked { .. })
}

fn distance_to_the_hole(place: Position) -> f64 {
    let (left, right) = HOLE;
    (left - place.x).max(place.x - right).max(0.0)
}

fn merit_of_the_approach(kiwi: &Enemy, litchi: &Enemy) -> f64 {
    let (Some(ice), Some(target), Condition::Frozen { .. }) =
        (kiwi.position(), litchi.position(), kiwi.condition())
    else {
        return 0.0;
    };
    let share_of_the_speed = if kiwi.strikes() { 1.0 } else { SHARE_OF_SLOW_ICE };
    let are_low = ice.y > NEAR_THE_BOTTOM && target.y > NEAR_THE_BOTTOM;
    let share_of_the_place = if are_low { 1.0 } else { SHARE_ABOVE_THE_BOTTOM };
    let closeness = (FAR_FROM_THE_KIWI - ice.distance_to(target)).max(0.0) / 2.0;
    let closeness_to_the_hole = (60.0 - distance_to_the_hole(target)).max(0.0) / 3.0;
    MERIT_OF_THE_ICE + share_of_the_place * (closeness * share_of_the_speed + closeness_to_the_hole)
}

fn merit_of_the_knock(litchi: &Enemy) -> f64 {
    match litchi.position().filter(|_| is_knocked(litchi)) {
        Some(place) if place.y > BOTTOM => {
            MERIT_OF_A_KNOCK_AT_THE_BOTTOM + 3.0 * (100.0 - distance_to_the_hole(place)).max(0.0)
        }
        Some(_) => MERIT_OF_A_KNOCK_ABOVE,
        None => 0.0,
    }
}

/// A game where nobody has died out of order, and the keys that lead there.
#[derive(Clone, Debug)]
struct Beginning<'level> {
    game: Game<'level>,
    deaths: Deaths,
    keys: Vec<Keys>,
}

const GAMES_KEPT: usize = 120;
const CONTINUATIONS: usize = 3;
const FRAMES_HELD: usize = 8;
const PERCENT_OF_WAITS: i32 = 8;
const PERCENT_OF_SETUPS_KEPT: i32 = 5;
const SETUPS_WANTED: usize = 40;
const LONGEST_FIRST_SETUP: usize = 640;
const LONGEST_SETUP: usize = 400;
const SETUPS_TRIED: usize = 5;
const LARGEST_LUCK: i32 = 300;
const MERIT_OF_A_LITCHI_AT_THE_BOTTOM: f64 = 300.0;
const MERIT_OF_THE_KIWI_AT_THE_BOTTOM: f64 = 500.0;
const LOWEST_FEET: f64 = 418.0;
const IGOR_CAN_REACH_THE_BOTTOM_BELOW: f64 = 340.0;
const FARTHEST_FROM_THE_KIWI: f64 = 160.0;

impl<'level> Beginning<'level> {
    /// The litchis go down on their own, at random. Igor brings the kiwi down and stays near her.
    fn set_up(&self, longest: usize, dice: &mut Dice) -> Vec<Beginning<'level>> {
        let mut games = vec![self.clone(); GAMES_KEPT];
        let mut ready = Vec::new();
        for _ in 0..longest / FRAMES_HELD {
            if games.is_empty() || ready.len() > SETUPS_WANTED {
                break;
            }
            let mut ranked: Vec<(f64, Beginning)> = Vec::with_capacity(games.len() * CONTINUATIONS);
            for game in games.iter().flat_map(|game| repeat_n(game, CONTINUATIONS)) {
                let Some(next) = game.go_on_at_random(dice) else { continue };
                if next.is_ready() && dice.roll(100) < PERCENT_OF_SETUPS_KEPT {
                    ready.push(next.clone());
                }
                ranked.push((next.merit() + f64::from(dice.roll(LARGEST_LUCK)), next));
            }
            ranked.sort_by(|(one, _), (other, _)| other.total_cmp(one));
            ranked.truncate(GAMES_KEPT);
            games = ranked.into_iter().map(|(_, game)| game).collect();
        }
        ready
    }

    /// Nothing when somebody dies or loses a shell.
    fn go_on_at_random(&self, dice: &mut Dice) -> Option<Beginning<'level>> {
        let keys = if dice.roll(100) < PERCENT_OF_WAITS { Keys::default() } else { random_keys(dice) };
        let mut next = self.clone();
        for _ in 0..FRAMES_HELD {
            next.game.play(keys);
            next.keys.push(keys);
            if next.game.outcome() != Outcome::Playing || has_lost_a_shell(&next.game) {
                return None;
            }
        }
        next.deaths.look_at(&next.game);
        (next.deaths.count() == self.deaths.count()).then_some(next)
    }

    fn litchis_to_knock(&self) -> impl Iterator<Item = Position> {
        litchis_to_knock(self.deaths.count())
            .iter()
            .filter_map(|&number| self.game.enemies()[number].position())
    }

    fn is_ready(&self) -> bool {
        let Some(kiwi) = self.game.enemies()[KIWI].position() else { return false };
        let igor = self.game.igor_position();
        kiwi.y > BOTTOM
            && self.litchis_to_knock().all(|litchi| litchi.y > BOTTOM)
            && igor.y > IGOR_CAN_REACH_THE_BOTTOM_BELOW
            && igor.distance_to(kiwi) < FARTHEST_FROM_THE_KIWI
    }

    fn merit(&self) -> f64 {
        let Some(kiwi) = self.game.enemies()[KIWI].position() else { return 0.0 };
        let igor = self.game.igor_position();
        let descent: f64 = self.litchis_to_knock().map(|litchi| (litchi.y / LOWEST_FEET).min(1.0)).sum();
        MERIT_OF_A_LITCHI_AT_THE_BOTTOM * descent
            + MERIT_OF_THE_KIWI_AT_THE_BOTTOM * progress_of_the_kiwi(kiwi)
            - (igor.x - kiwi.x).abs() / 2.0
            - (igor.y - kiwi.y).abs()
    }

    /// The best keys found from here, the games where each of the first two litchis has just died, and the end.
    fn throw(&self, known: &[Vec<Keys>], dice: &mut Dice) -> Option<Throw<'level>> {
        let longest = if self.deaths.count() == 0 { LONGEST_FIRST_SETUP } else { LONGEST_SETUP };
        let setups =
            (0..SETUPS_TRIED).map(|_| self.set_up(longest, dice)).find(|setups| !setups.is_empty())?;
        let setup = pick(&setups, dice)?;
        let start = KiwiThrow::from(setup.game.clone(), setup.deaths.clone());
        let best = THROW.run(&start, known, dice);
        let keys_from_the_setup = best.keys_until_the_peak().to_vec();
        Some(Throw {
            next_beginnings: setup.beginnings_after_each_death(&keys_from_the_setup, dice),
            keys_from_the_entrance: [&setup.keys[..], &keys_from_the_setup].concat(),
            keys_from_the_setup,
            merit: best.end.peak.merit,
            is_the_order: best.end.is_done(),
        })
    }

    /// Only those from which another throw can be prepared.
    fn beginnings_after_each_death(&self, keys: &[Keys], dice: &mut Dice) -> Vec<Beginning<'level>> {
        let mut now = self.clone();
        let mut beginnings = Vec::new();
        for &keys in keys {
            let deaths_so_far = now.deaths.count();
            now.game.play(keys);
            now.keys.push(keys);
            now.deaths.look_at(&now.game);
            let deaths = now.deaths.count();
            if deaths > deaths_so_far && deaths < THROWS && !now.set_up(LONGEST_SETUP, dice).is_empty() {
                beginnings.push(now.clone());
            }
        }
        beginnings
    }
}

/// From 0 to 1. She has to climb out of her room before she can go down.
fn progress_of_the_kiwi(place: Position) -> f64 {
    let is_in_her_room = place.x > 319.0 && place.y > 290.0;
    if place.y > BOTTOM {
        1.0
    } else if is_in_her_room {
        (360.0 - place.y).max(0.0) / 200.0
    } else if place.y > 310.0 {
        let closeness_to_the_way_down = 1.0 - (place.x - 290.0).abs() / 200.0;
        0.75 + closeness_to_the_way_down.max(0.0) / 10.0
    } else if place.y > 250.0 {
        0.45 + (320.0 - place.x).max(0.0) / 2000.0
    } else {
        0.35
    }
}

struct Throw<'level> {
    keys_from_the_entrance: Vec<Keys>,
    keys_from_the_setup: Vec<Keys>,
    next_beginnings: Vec<Beginning<'level>>,
    merit: f64,
    is_the_order: bool,
}

const BEGINNINGS_KEPT: usize = 40;
const THROWS_LEARNED: usize = 40;

/// What is known of a throw: from which games to start, and what has worked the best so far.
#[derive(Default)]
struct Lesson<'level> {
    beginnings: Vec<Beginning<'level>>,
    ranked_keys: Vec<(f64, Vec<Keys>)>,
}

impl<'level> Lesson<'level> {
    fn add_a_beginning(&mut self, beginning: Beginning<'level>) {
        self.beginnings.push(beginning);
        self.beginnings.sort_by_key(|beginning| beginning.keys.len());
        self.beginnings.dedup_by_key(|beginning| beginning.keys.len());
        self.beginnings.truncate(BEGINNINGS_KEPT);
    }

    fn learn(&mut self, merit: f64, keys: Vec<Keys>) {
        self.ranked_keys.push((merit, keys));
        self.ranked_keys.sort_by(|(one, _), (other, _)| other.total_cmp(one));
        self.ranked_keys.truncate(THROWS_LEARNED);
    }

    /// The quickest ones come more often.
    fn pick_a_beginning(&self, dice: &mut Dice) -> Option<&Beginning<'level>> {
        let count = self.beginnings.len() as i32;
        let place = dice.roll(count).min(dice.roll(count));
        self.beginnings.get(place as usize)
    }

    fn known_keys(&self) -> Vec<Vec<Keys>> {
        self.ranked_keys.iter().map(|(_, keys)| keys.clone()).collect()
    }
}

/// Keys that do the whole order. Each round learns from the throws of the previous ones.
pub fn find_orders(start: &Game, rounds: usize, dice: &mut Dice) -> Vec<Vec<Keys>> {
    let mut lessons: [Lesson; THROWS] = Default::default();
    lessons[0].add_a_beginning(Beginning {
        game: start.clone(),
        deaths: Deaths::default(),
        keys: Vec::new(),
    });
    let mut orders = Vec::new();
    for _ in 0..rounds {
        let known = lessons.each_ref().map(Lesson::known_keys);
        let throws = in_every_search(dice, |mut dice| {
            let chosen = dice.roll(THROWS as i32) as usize;
            let number = (0..=chosen).rev().find(|&number| !lessons[number].beginnings.is_empty())?;
            let beginning = lessons[number].pick_a_beginning(&mut dice)?;
            beginning.throw(&known[number], &mut dice).map(|throw| (number, throw))
        });
        for (number, throw) in throws {
            lessons[number].learn(throw.merit, throw.keys_from_the_setup);
            for beginning in throw.next_beginnings {
                lessons[beginning.deaths.count()].add_a_beginning(beginning);
            }
            if throw.is_the_order {
                orders.push(throw.keys_from_the_entrance);
            }
        }
    }
    orders
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::sync::OnceLock;

    use super::*;
    use crate::level::Level;
    use crate::search::FIRST_DICE;

    const LEVEL: &str = "../hammerfest-tas/games/derniers-ordres/src/levels/deepnight/82.2/01.lvl";
    const RECORDING: &str = include_str!("../../../tests/recordings/the_order_82_2.txt");

    const FRAMES_BEFORE_THE_FIRST_THROW: usize = 560;

    fn start() -> Game<'static> {
        static THE_LEVEL: OnceLock<Level> = OnceLock::new();
        let level = THE_LEVEL.get_or_init(|| Level::load(Path::new(LEVEL)).unwrap());
        let (entrance, _) = RECORDING.split_once(" bombs ").unwrap();
        Game::start(level, entrance.parse().unwrap())
    }

    fn keys_played() -> Vec<Keys> {
        let frames = RECORDING.lines().skip(1);
        frames.map(|frame| frame.split(' ').next().unwrap().parse().unwrap()).collect()
    }

    fn play(keys: &[Keys]) -> KiwiThrow<'static> {
        let mut attempt = KiwiThrow::from(start(), Deaths::default());
        for &keys in keys {
            if attempt.is_over() {
                break;
            }
            attempt.play(keys);
        }
        attempt
    }

    #[test]
    fn the_order_played_in_the_real_game_is_done() {
        assert!(play(&keys_played()).is_done());
    }

    #[test]
    fn a_death_in_order_is_worth_more_than_any_knock() {
        let keys = keys_played();
        let (setup, throw) = keys.split_at(FRAMES_BEFORE_THE_FIRST_THROW);
        let mut game = start();
        for &keys in setup {
            game.play(keys);
        }
        let mut attempt = KiwiThrow::from(game, Deaths::default());
        let mut merit_of_the_knock = Peak::NONE.merit;

        for &keys in throw {
            attempt.play(keys);
            if attempt.deaths_in_order() > 0 {
                break;
            }
            merit_of_the_knock = attempt.peak().merit;
        }

        assert_eq!(attempt.deaths_in_order(), 1);
        assert!(attempt.merit() > merit_of_the_knock);
    }

    #[test]
    fn everybody_is_in_place_after_a_setup() {
        let mut dice = Dice::with_state(FIRST_DICE);
        let entrance = Beginning { game: start(), deaths: Deaths::default(), keys: Vec::new() };

        let setups = (0..SETUPS_TRIED).flat_map(|_| entrance.set_up(LONGEST_FIRST_SETUP, &mut dice)).next();

        let replayed = setups.map(|setup| {
            let mut game = start();
            for &keys in &setup.keys {
                game.play(keys);
            }
            Beginning { game, ..setup }.is_ready()
        });
        assert_eq!(replayed, Some(true));
    }
}
