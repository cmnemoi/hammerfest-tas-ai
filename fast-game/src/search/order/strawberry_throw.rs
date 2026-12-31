//! How to do the order 15.11.1: one frozen strawberry, thrown to the left above the spikes, knocks the
//! litchis while they are on the platforms at the bottom, and falls into the void before them.
//!
//! This is the only part of the search that knows the level.

use super::deaths::Deaths;
use super::evolution::{Attempt, Peak, random_keys};
use crate::dice::Dice;
use crate::enemy::{Condition, Enemy};
use crate::game::{Game, Outcome};
use crate::geometry::Position;
use crate::keys::Keys;

const STRAWBERRY: usize = 0;
const LEFT_OF_HER_ROOM: f64 = 319.0;
const TOP_OF_THE_SHAFTS: f64 = 100.0;
const TOP_OF_HER_ROOM: f64 = 300.0;
const FLOOR_OF_HER_ROOM: f64 = 360.0;
const BELOW_HER_FLOOR: f64 = 380.0;
const RIGHT_BORDER: f64 = 389.0;
const LEFT_OF_THE_SPIKES: f64 = 300.0;
const LOWEST_FLIGHT: f64 = 445.0;
const LITCHIS_ARE_AT_THE_BOTTOM_BELOW: f64 = 418.0;

const BLAST_RADIUS: f64 = 60.0;
const FUSE: f64 = 45.0;

const MERIT_OF_A_FALL: f64 = 50.0;
const MERIT_BELOW_THE_FLOOR: f64 = 150.0;
const MERIT_OF_A_BOMB_BESIDE_HER: f64 = 100.0;
const MERIT_OF_PASSING_THE_SPIKES: f64 = 340.0;
const MERIT_OF_A_KNOCK: f64 = 300.0;
const MERIT_OF_A_DEATH_IN_ORDER: f64 = 2000.0;
const COST_OF_LOSING_IGOR: f64 = 25.0;

const PROMISE_OF_A_FLIGHT: usize = 4;
const PROMISE_OF_AN_ORDER: usize = 8;

#[derive(Clone, Debug)]
pub struct StrawberryThrow<'level> {
    pub game: Game<'level>,
    deaths: Deaths,
    have_been_knocked: Vec<bool>,
    frames: usize,
    shortest_way_to_her_room: f64,
    best_flight: f64,
    is_over: bool,
    peak: Peak,
}

impl<'level> StrawberryThrow<'level> {
    pub fn from(game: Game<'level>) -> StrawberryThrow<'level> {
        StrawberryThrow {
            deaths: Deaths::default(),
            have_been_knocked: vec![false; game.enemies().len()],
            frames: 0,
            shortest_way_to_her_room: way_to_her_room(game.igor_position()),
            best_flight: 0.0,
            is_over: false,
            peak: Peak::NONE,
            game,
        }
    }

    pub fn passes_the_spikes(&self) -> bool {
        self.best_flight > MERIT_OF_PASSING_THE_SPIKES
    }

    pub fn is_done(&self) -> bool {
        self.deaths.are_in_order() && self.deaths.count() == self.game.enemies().len()
    }

    fn merit(&self) -> f64 {
        let way = self.best_flight - self.shortest_way_to_her_room;
        if !self.deaths.are_in_order() {
            return way;
        }
        let knocks = self.have_been_knocked.iter().filter(|&&was_knocked| was_knocked).count();
        let litchis_dead = self.deaths.count().saturating_sub(1);
        way + MERIT_OF_A_KNOCK * knocks as f64 + MERIT_OF_A_DEATH_IN_ORDER * litchis_dead as f64
    }

    /// Once the strawberry is dead, only the litchis already knocked can still die.
    fn has_no_hope_left(&self) -> bool {
        let nobody_falls = !self
            .game
            .enemies()
            .iter()
            .any(|enemy| enemy.position().is_some() && is_knocked(enemy.condition()));
        self.deaths.count() > 0 && (nobody_falls || !self.deaths.are_in_order())
    }
}

impl Attempt for StrawberryThrow<'_> {
    fn play(&mut self, keys: Keys) {
        self.game.play(keys);
        if self.game.outcome() == Outcome::Unknown {
            self.is_over = true;
            return;
        }
        self.frames += 1;
        self.deaths.look_at(&self.game);
        for (was_knocked, enemy) in self.have_been_knocked.iter_mut().zip(self.game.enemies()) {
            *was_knocked |= is_knocked(enemy.condition());
        }
        self.shortest_way_to_her_room =
            self.shortest_way_to_her_room.min(way_to_her_room(self.game.igor_position()));
        self.best_flight = self.best_flight.max(merit_of_her_flight(&self.game));
        self.peak.rise_to(self.merit(), self.frames);
        if self.game.outcome() == Outcome::Died && !self.is_done() {
            self.peak.merit -= COST_OF_LOSING_IGOR;
        }
        self.is_over = self.game.outcome() != Outcome::Playing || self.is_done() || self.has_no_hope_left();
    }

    fn is_over(&self) -> bool {
        self.is_over
    }

    fn peak(&self) -> Peak {
        self.peak
    }

    fn promise(&self) -> usize {
        match (self.deaths.are_in_order() && self.deaths.count() > 1, self.passes_the_spikes()) {
            (true, _) => PROMISE_OF_AN_ORDER,
            (false, true) => PROMISE_OF_A_FLIGHT,
            (false, false) => 1,
        }
    }
}

fn is_knocked(condition: Condition) -> bool {
    matches!(condition, Condition::Knocked { .. })
}

/// Igor can only enter from above.
fn way_to_her_room(igor: Position) -> f64 {
    if igor.x > LEFT_OF_HER_ROOM {
        (FLOOR_OF_HER_ROOM - igor.y).abs()
    } else {
        FLOOR_OF_HER_ROOM + (LEFT_OF_HER_ROOM - igor.x) + 2.0 * (igor.y - TOP_OF_THE_SHAFTS).max(0.0)
    }
}

/// She slides to the right border, falls along it, and a bomb that falls with her sends her to the left.
fn merit_of_her_flight(game: &Game) -> f64 {
    let strawberry = &game.enemies()[STRAWBERRY];
    let (Some(place), Condition::Frozen { .. }) = (strawberry.position(), strawberry.condition()) else {
        return 0.0;
    };
    if place.y <= FLOOR_OF_HER_ROOM {
        ((place.x - LEFT_OF_HER_ROOM) / 2.0).max(0.0)
    } else if place.y <= BELOW_HER_FLOOR {
        MERIT_OF_A_FALL + place.y - FLOOR_OF_HER_ROOM
    } else if place.y > LOWEST_FLIGHT {
        MERIT_BELOW_THE_FLOOR
    } else if place.x < LEFT_OF_THE_SPIKES {
        MERIT_OF_PASSING_THE_SPIKES + 2.0 * (LEFT_OF_THE_SPIKES - place.x)
    } else {
        let bomb_beside_her = MERIT_OF_A_BOMB_BESIDE_HER * readiness_of_the_bombs(game, place);
        MERIT_BELOW_THE_FLOOR + bomb_beside_her.max(RIGHT_BORDER - place.x)
    }
}

/// From 0 to 1, when a bomb on her right is about to explode against her.
fn readiness_of_the_bombs(game: &Game, strawberry: Position) -> f64 {
    let burning_on_her_right =
        game.bombs().iter().filter(|bomb| !bomb.is_exploding() && bomb.position().x > strawberry.x - 2.0);
    burning_on_her_right
        .map(|bomb| {
            let closeness = 1.0 - bomb.position().distance_to(strawberry) / BLAST_RADIUS;
            closeness.max(0.0) * (1.0 - bomb.fuse_left() / FUSE).max(0.0)
        })
        .fold(0.0, f64::max)
}

/// A game where everybody is in place for the throw, and the keys that lead there.
#[derive(Clone, Debug)]
pub struct Setup<'level> {
    pub game: Game<'level>,
    pub keys: Vec<Keys>,
}

const GAMES_KEPT: usize = 150;
const CONTINUATIONS: usize = 3;
const FRAMES_HELD: usize = 8;
const PERCENT_OF_WAITS: i32 = 40;
const PERCENT_OF_SETUPS_KEPT: i32 = 5;
const MERIT_OF_A_LITCHI_AT_THE_BOTTOM: f64 = 250.0;
const LARGEST_LUCK: i32 = 250;

/// The litchis go down on their own, at random: Igor only has to stay alive and reach the strawberry.
pub fn set_up<'level>(start: &Game<'level>, longest: usize, dice: &mut Dice) -> Vec<Setup<'level>> {
    let mut games = vec![Setup { game: start.clone(), keys: Vec::new() }; GAMES_KEPT];
    let mut ready = Vec::new();
    for _ in 0..longest / FRAMES_HELD {
        if games.is_empty() {
            break;
        }
        let mut ranked: Vec<(f64, Setup)> = Vec::with_capacity(games.len() * CONTINUATIONS);
        for setup in games.iter().flat_map(|setup| std::iter::repeat_n(setup, CONTINUATIONS)) {
            let Some(setup) = setup.go_on_at_random(dice) else { continue };
            if setup.is_ready() && dice.roll(100) < PERCENT_OF_SETUPS_KEPT {
                ready.push(setup.clone());
            }
            ranked.push((setup.merit() + f64::from(dice.roll(LARGEST_LUCK)), setup));
        }
        ranked.sort_by(|(one, _), (other, _)| other.total_cmp(one));
        ranked.truncate(GAMES_KEPT);
        games = ranked.into_iter().map(|(_, setup)| setup).collect();
    }
    ready
}

impl<'level> Setup<'level> {
    /// Nothing when Igor dies, or when the strawberry leaves her room.
    fn go_on_at_random(&self, dice: &mut Dice) -> Option<Setup<'level>> {
        let keys = if dice.roll(100) < PERCENT_OF_WAITS { Keys::default() } else { random_keys(dice) };
        let mut next = self.clone();
        for _ in 0..FRAMES_HELD {
            next.game.play(keys);
            next.keys.push(keys);
            if next.game.outcome() != Outcome::Playing {
                return None;
            }
        }
        let strawberry = next.game.enemies()[STRAWBERRY].position()?;
        (strawberry.y < BELOW_HER_FLOOR).then_some(next)
    }

    fn is_ready(&self) -> bool {
        let igor = self.game.igor_position();
        let is_in_her_room = igor.x > LEFT_OF_HER_ROOM && igor.y > TOP_OF_HER_ROOM;
        is_in_her_room && self.litchis_at_the_bottom() == self.game.enemies().len() - 1
    }

    fn merit(&self) -> f64 {
        let descent: f64 =
            self.litchis().map(|litchi| (litchi.y / LITCHIS_ARE_AT_THE_BOTTOM_BELOW).clamp(0.0, 1.0)).sum();
        MERIT_OF_A_LITCHI_AT_THE_BOTTOM * descent - way_to_her_room(self.game.igor_position())
    }

    fn litchis_at_the_bottom(&self) -> usize {
        self.litchis()
            .filter(|litchi| litchi.y > LITCHIS_ARE_AT_THE_BOTTOM_BELOW && litchi.x < LEFT_OF_THE_SPIKES)
            .count()
    }

    fn litchis(&self) -> impl Iterator<Item = Position> {
        self.game.enemies().iter().skip(STRAWBERRY + 1).filter_map(Enemy::position)
    }
}
