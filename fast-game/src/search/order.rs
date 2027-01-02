//! Looks for a way to do an order: the enemies must die as they appear, then Igor takes the big crystal.
//!
//! Each order needs its own strategy: `strawberry_throw` does 15.11.1, `kiwi_throws` does 82.2, `black_bombs`
//! does 54.6, and `frozen_falls` does 54.12.1G.8. The rest is the same for every order.

mod any_order;
mod black_bombs;
mod crystal;
mod deaths;
mod evolution;
mod frozen_falls;
mod kiwi_throws;
mod strawberry_throw;
#[cfg(test)]
pub mod the_order_in_the_real_game;

use std::fmt;
use std::iter::repeat_n;
use std::str::FromStr;

use super::{FIRST_DICE, LARGEST_DICE, Route, in_parallel, keep_the_quickest};
use crate::dice::Dice;
use crate::entrance::Entrance;
use crate::game::Game;
use crate::keys::Keys;
use crate::level::Level;
pub use crystal::CrystalCatch;
pub use evolution::Attempt;
use evolution::{Candidate, Evolution, change_after, pick};
use strawberry_throw::{StrawberryThrow, set_up};

const SEARCHES_IN_A_ROUND: usize = 16;
const THROWS_KNOWN: usize = 40;
const LONGEST_SETUP: usize = 528;
/// The luck of the litchis is not always good.
const SETUPS_TRIED: usize = 40;
const LONGEST_THROW: usize = 260;
/// The enemies get angrier soon after, in a way that has not been written.
const LONGEST_ORDER: usize = 960;
const THROW: Evolution =
    Evolution { population: 24, patience: 5_000, longest: LONGEST_THROW, frames_after_the_peak: 130 };

const ROUNDS_OF_VARIANTS: usize = 2;
const VARIANTS_IN_A_SEARCH: usize = 25_000;
const LONGEST_WAIT_ADDED: i32 = 90;
const LONGEST_WAIT_REMOVED: i32 = 20;
const FRAMES_ALWAYS_CHANGED: usize = 100;
const EARLIEST_CHANGE: i32 = 300;

const ORDERS_KEPT: usize = 4;
const FRAMES_BEFORE_THE_CLIMB: usize = 75;
const LONGEST_CATCH: usize = 200;
const CATCH: Evolution = Evolution {
    population: 30,
    patience: 10_000,
    longest: LONGEST_CATCH,
    frames_after_the_peak: LONGEST_CATCH,
};

/// The orders that the search knows how to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KnownOrder {
    StrawberryThenLitchis,
    KiwiAmongLitchis,
    LitchisBesideTheWall,
    LitchisOnBothSidesOfAWall,
}

/// The names that the contrée gives to them.
impl FromStr for KnownOrder {
    type Err = UnknownOrder;

    fn from_str(name: &str) -> Result<KnownOrder, UnknownOrder> {
        match name {
            "15.11.1" => Ok(KnownOrder::StrawberryThenLitchis),
            "82.2" => Ok(KnownOrder::KiwiAmongLitchis),
            "54.6" => Ok(KnownOrder::LitchisBesideTheWall),
            "54.12.1G.8" => Ok(KnownOrder::LitchisOnBothSidesOfAWall),
            unknown => Err(UnknownOrder(unknown.to_owned())),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnknownOrder(String);

impl fmt::Display for UnknownOrder {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "the order {} has no strategy yet", self.0)
    }
}

impl std::error::Error for UnknownOrder {}

#[derive(Clone, Copy, Debug)]
pub struct OrderEffort {
    pub rounds: usize,
    pub routes_wanted: usize,
    /// Another seed finds other routes.
    pub seed: u32,
}

/// The quickest ways to do the order and take the crystal, from the quickest one. The same effort
/// always finds the same ones.
pub fn find_order_routes(
    order: KnownOrder,
    level: &Level,
    entrance: Entrance,
    effort: OrderEffort,
) -> Vec<Route> {
    let start = Game::start(level, entrance);
    let mut dice = Dice::with_state(FIRST_DICE + effort.seed);
    if let Ok(path) = std::env::var("TELL_MERIT") {
        let text = std::fs::read_to_string(path).unwrap();
        let keys: Vec<Keys> =
            text.lines().skip(1).map(|frame| frame.split(' ').next().unwrap().parse().unwrap()).collect();
        any_order::tell_the_merit(level, entrance, &start, &keys);
        return Vec::new();
    }
    let mut orders = match order {
        _ if std::env::var("ANY").is_ok() => {
            any_order::find_orders(level, entrance, &start, effort.rounds, &mut dice)
        }
        KnownOrder::StrawberryThenLitchis => {
            let throws = find_throws(&start, effort.rounds, &mut dice);
            find_orders(&start, throws, &mut dice)
        }
        KnownOrder::KiwiAmongLitchis => kiwi_throws::find_orders(&start, effort.rounds, &mut dice),
        KnownOrder::LitchisBesideTheWall => black_bombs::find_orders(&start, effort.rounds, &mut dice),
        KnownOrder::LitchisOnBothSidesOfAWall => frozen_falls::find_orders(&start, effort.rounds, &mut dice),
    };
    orders.sort_by_key(Vec::len);
    orders.truncate(ORDERS_KEPT);
    let mut routes = in_every_search(&mut dice, |mut dice| {
        pick(&orders, &mut dice).and_then(|order| catch_the_crystal(&start, order, CATCH, &mut dice))
    });
    keep_the_quickest(&mut routes, effort.routes_wanted);
    routes
}

/// The quickest orders around these throws, then around the orders found.
fn find_orders(start: &Game, throws: Vec<Vec<Keys>>, dice: &mut Dice) -> Vec<Vec<Keys>> {
    let mut known = throws;
    let mut orders: Vec<Vec<Keys>> = Vec::new();
    for _ in 0..ROUNDS_OF_VARIANTS {
        known.extend(orders.iter().cloned());
        let throw = StrawberryThrow::from(start.clone());
        let bases: Vec<Candidate<StrawberryThrow>> =
            known.iter().map(|keys| Candidate::starting(&throw, keys.clone(), LONGEST_ORDER)).collect();
        orders.extend(in_every_search(dice, |mut dice| {
            find_orders_around(&bases, VARIANTS_IN_A_SEARCH, &mut dice)
        }));
        orders.sort_by_key(Vec::len);
        orders.dedup_by_key(|keys| keys.len());
        orders.truncate(ORDERS_KEPT);
    }
    orders
}

fn in_every_search<Output: Send, Outputs: IntoIterator<Item = Output>>(
    dice: &mut Dice,
    work: impl Fn(Dice) -> Outputs + Sync,
) -> Vec<Output> {
    let dice_of_each: Vec<Dice> =
        (0..SEARCHES_IN_A_ROUND).map(|_| Dice::with_state(dice.roll(LARGEST_DICE) as u32 + 1)).collect();
    in_parallel(&dice_of_each, |&dice| work(dice))
}

/// Keys that knock a litchi or almost do, from the entrance. Each round learns from the throws of
/// the previous ones.
fn find_throws(start: &Game, rounds: usize, dice: &mut Dice) -> Vec<Vec<Keys>> {
    let mut throws: Vec<Throw> = Vec::new();
    for _ in 0..rounds {
        let known: Vec<Vec<Keys>> = throws.iter().map(|throw| throw.keys_from_the_setup.clone()).collect();
        throws.extend(in_every_search(dice, |mut dice| find_a_throw(start, &known, &mut dice)));
        throws.sort_by(|one, other| other.merit.total_cmp(&one.merit));
        throws.truncate(THROWS_KNOWN);
    }
    throws.into_iter().map(|throw| throw.keys_from_the_entrance).collect()
}

struct Throw {
    keys_from_the_entrance: Vec<Keys>,
    keys_from_the_setup: Vec<Keys>,
    merit: f64,
}

fn find_a_throw(start: &Game, known: &[Vec<Keys>], dice: &mut Dice) -> Option<Throw> {
    let setups =
        (0..SETUPS_TRIED).map(|_| set_up(start, LONGEST_SETUP, dice)).find(|setups| !setups.is_empty())?;
    let setup = pick(&setups, dice)?;
    let best = THROW.run(&StrawberryThrow::from(setup.game.clone()), known, dice);
    let keys_from_the_setup = best.keys_until_the_peak().to_vec();
    best.end.passes_the_spikes().then(|| Throw {
        keys_from_the_entrance: [&setup.keys[..], &keys_from_the_setup].concat(),
        keys_from_the_setup,
        merit: best.end.peak().merit,
    })
}

/// The litchis roll dice all the time: a wait or any other change before a good throw puts them elsewhere.
fn find_orders_around(
    bases: &[Candidate<StrawberryThrow>],
    variants: usize,
    dice: &mut Dice,
) -> Vec<Vec<Keys>> {
    let mut orders = Vec::new();
    for _ in 0..variants {
        let Some(base) = pick(bases, dice) else { break };
        let frames_changed = FRAMES_ALWAYS_CHANGED + dice.roll(EARLIEST_CHANGE) as usize;
        let first_change = base.keys.len().saturating_sub(frames_changed);
        let keys = change_the_waits(first_change, &base.keys, dice);
        let variant = base.changed(keys, first_change, LONGEST_ORDER);
        if variant.end.is_done() {
            let mut keys = variant.keys;
            keys.resize(variant.end.peak().frames, Keys::default());
            orders.push(keys);
        }
    }
    orders
}

fn change_the_waits(first_change: usize, keys: &[Keys], dice: &mut Dice) -> Vec<Keys> {
    let mut changed = keys.to_vec();
    for _ in 0..=dice.roll(2) {
        let place = first_change + dice.roll((changed.len() - first_change) as i32) as usize;
        match dice.roll(3) {
            0 => {
                let wait = dice.roll(LONGEST_WAIT_ADDED) as usize + 1;
                changed.splice(place..place, repeat_n(Keys::default(), wait));
            }
            1 => {
                let end = (place + 1 + dice.roll(LONGEST_WAIT_REMOVED) as usize).min(changed.len());
                if changed[place..end].iter().all(|&keys| keys == Keys::default()) {
                    changed.drain(place..end);
                }
            }
            _ => changed = change_after(first_change, &changed, dice),
        }
    }
    changed
}

/// Igor no longer matters to the enemies once the strawberry is thrown: he can go to the crystal.
fn catch_the_crystal(start: &Game, order: &[Keys], evolution: Evolution, dice: &mut Dice) -> Option<Route> {
    let (until_the_throw, after_it) = order.split_at(order.len().saturating_sub(FRAMES_BEFORE_THE_CLIMB));
    let mut game = start.clone();
    for &keys in until_the_throw {
        game.play(keys);
    }
    let best = evolution.run(&CrystalCatch::after(game), &[after_it.to_vec()], dice);
    let keys = [until_the_throw, best.keys_until_the_peak()].concat();
    best.end.is_caught.then(|| Route::ending_like(&best.end.game, keys))
}

#[cfg(test)]
mod tests {
    use super::*;
    use the_order_in_the_real_game::{keys_played, start};

    const FRAMES_OF_THE_ORDER: usize = 628;

    #[test]
    fn an_order_without_strategy_is_refused() {
        assert_eq!("82.2".parse(), Ok(KnownOrder::KiwiAmongLitchis));
        assert_eq!("54.6".parse(), Ok(KnownOrder::LitchisBesideTheWall));
        assert_eq!("54.12.1G.8".parse(), Ok(KnownOrder::LitchisOnBothSidesOfAWall));
        assert_eq!("82.3".parse::<KnownOrder>(), Err(UnknownOrder("82.3".to_owned())));
    }

    fn dice() -> Dice {
        Dice::with_state(FIRST_DICE)
    }

    #[test]
    fn a_known_order_gives_other_ones_at_least_as_quick() {
        let known = Candidate::starting(&StrawberryThrow::from(start()), keys_played(), LONGEST_ORDER);
        assert!(known.end.is_done());

        let orders = find_orders_around(&[known], 300, &mut dice());

        assert!(orders.iter().any(|keys| keys.len() <= FRAMES_OF_THE_ORDER));
        assert!(orders.iter().all(|keys| {
            let replayed = Candidate::starting(&StrawberryThrow::from(start()), keys.clone(), keys.len());
            replayed.end.is_done()
        }));
    }

    #[test]
    fn igor_finds_his_way_to_the_crystal() {
        let order = &keys_played()[..FRAMES_OF_THE_ORDER];

        let quick = Evolution { population: 10, patience: 500, ..CATCH };

        let route = catch_the_crystal(&start(), order, quick, &mut dice()).unwrap();

        assert!(route.frames() <= FRAMES_OF_THE_ORDER + 10, "{} frames", route.frames());
    }

    #[test]
    fn everybody_is_in_place_after_the_setup() {
        let mut dice = dice();
        let setups = (0..SETUPS_TRIED).flat_map(|_| set_up(&start(), LONGEST_SETUP, &mut dice)).next();

        let replayed = setups.map(|setup| {
            let mut game = start();
            for &keys in &setup.keys {
                game.play(keys);
            }
            game.igor_position() == setup.game.igor_position()
        });

        assert_eq!(replayed, Some(true));
    }
}
