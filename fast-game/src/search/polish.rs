//! Improves a route by changing it at random, a few frames at a time.

use super::{CHOICES, Route};
use crate::dice::Dice;
use crate::game::{Game, Outcome};
use crate::keys::Keys;

const LONGEST_CHANGE: i32 = 12;

/// Keeps every change that is not worse: one that brings nothing may open the way to a good one.
pub fn improve(route: &Route, start: &Game, dice: &mut Dice, tries: usize, refuses_bombs: bool) -> Route {
    let mut best = route.clone();
    for _ in 0..tries {
        let changed = change(&best.keys, dice, refuses_bombs);
        if let Some(route) = follow(&changed, start).filter(|route| is_as_good(route, &best, refuses_bombs)) {
            best = route;
        }
    }
    best
}

fn is_as_good(route: &Route, best: &Route, refuses_bombs: bool) -> bool {
    if refuses_bombs { route.rank() <= best.rank() } else { route.frames() <= best.frames() }
}

fn change(keys: &[Keys], dice: &mut Dice, removes_bombs: bool) -> Vec<Keys> {
    let mut changed = keys.to_vec();
    let place = dice.roll(keys.len() as i32) as usize;
    let end = (place + 1 + dice.roll(LONGEST_CHANGE) as usize).min(keys.len());
    match dice.roll(if removes_bombs { 5 } else { 4 }) {
        0 => {
            changed.drain(place..end);
        }
        1 => {
            changed.splice(place..place, vec![keys[place]; end - place]);
        }
        2 => changed[place..end].fill(keys[place]),
        4 => changed[place..end].iter_mut().for_each(|keys| keys.bomb = false),
        _ => {
            let choice = CHOICES[dice.roll(CHOICES.len() as i32) as usize];
            changed[place..end].fill(choice.parse().unwrap_or_default());
        }
    }
    changed
}

/// The route that these keys make, if they lead out of the level. The last keys are held on for a
/// while when there are too few of them.
fn follow(keys: &[Keys], start: &Game) -> Option<Route> {
    let last = *keys.last()?;
    let mut game = start.clone();
    let mut played = Vec::with_capacity(keys.len());
    for keys in keys.iter().copied().chain(std::iter::repeat_n(last, LONGEST_CHANGE as usize)) {
        game.play(keys);
        played.push(keys);
        match game.outcome() {
            Outcome::Playing => {}
            Outcome::Left => return Some(Route::ending_like(&game, played)),
            Outcome::Died | Outcome::Unknown => return None,
        }
    }
    None
}
