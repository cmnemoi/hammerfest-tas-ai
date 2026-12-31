//! Improves a route by changing it at random, a few frames at a time.

use super::{CHOICES, Route};
use crate::dice::Dice;
use crate::game::{Game, Outcome};
use crate::keys::Keys;

const LONGEST_CHANGE: i32 = 12;

/// Keeps every change that is not worse: one that brings nothing may open the way to a good one.
pub fn improve(route: &Route, start: &Game, dice: &mut Dice, tries: usize) -> Route {
    #[cfg(feature = "checkpoints")]
    {
        improve_from_checkpoints(route, start, dice, tries)
    }
    #[cfg(not(feature = "checkpoints"))]
    {
        improve_from_start(route, start, dice, tries)
    }
}

#[cfg(any(test, not(feature = "checkpoints")))]
fn improve_from_start(route: &Route, start: &Game, dice: &mut Dice, tries: usize) -> Route {
    let mut best = route.clone();
    for _ in 0..tries {
        let changed = change(&best.keys, dice);
        if let Some(route) = follow(&changed, start).filter(|route| route.frames() <= best.frames()) {
            best = route;
        }
    }
    best
}

/// The checkpoint at index n precedes frame n * STRIDE. Build only prefixes a trial actually uses.
#[cfg(any(test, feature = "checkpoints"))]
fn improve_from_checkpoints(route: &Route, start: &Game, dice: &mut Dice, tries: usize) -> Route {
    const STRIDE: usize = 16;
    let mut best = route.clone();
    let mut checkpoints = vec![start.clone()];
    for _ in 0..tries {
        let changed = change(&best.keys, dice);
        let shared = best.keys.iter().zip(&changed).take_while(|(left, right)| left == right).count();
        if shared == best.frames() || changed.is_empty() {
            continue;
        }
        // Keep at least one key for the final hold, even when a deletion leaves just a prefix.
        let index = shared.min(changed.len() - 1) / STRIDE;
        while checkpoints.len() <= index {
            let from = (checkpoints.len() - 1) * STRIDE;
            let mut next = checkpoints.last().unwrap().clone();
            for &keys in &best.keys[from..from + STRIDE] {
                next.play(keys);
            }
            checkpoints.push(next);
        }
        let offset = index * STRIDE;
        if let Some(mut suffix) = follow(&changed[offset..], &checkpoints[index])
            && offset + suffix.frames() <= best.frames()
        {
            checkpoints.truncate(index + 1);
            best.keys.truncate(offset);
            best.keys.append(&mut suffix.keys);
            best.bombs_for_nothing = suffix.bombs_for_nothing;
        }
    }
    best
}

fn change(keys: &[Keys], dice: &mut Dice) -> Vec<Keys> {
    let mut changed = keys.to_vec();
    let place = dice.roll(keys.len() as i32) as usize;
    let end = (place + 1 + dice.roll(LONGEST_CHANGE) as usize).min(keys.len());
    match dice.roll(4) {
        0 => {
            changed.drain(place..end);
        }
        1 => {
            changed.splice(place..place, vec![keys[place]; end - place]);
        }
        2 => changed[place..end].fill(keys[place]),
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

/// Removes the bombs whose absence costs no frame. A bomb that brings a better luck is not one of them.
pub fn without_needless_bombs(route: Route, start: &Game) -> Route {
    let mut best = route;
    let mut frame = 0;
    while frame < best.frames() {
        let presses = best.keys[frame].bomb && (frame == 0 || !best.keys[frame - 1].bomb);
        if presses {
            let mut keys = best.keys.clone();
            keys[frame..].iter_mut().take_while(|keys| keys.bomb).for_each(|keys| keys.bomb = false);
            if let Some(route) = follow(&keys, start).filter(|route| route.frames() <= best.frames()) {
                best = route;
            }
        }
        frame += 1;
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::Level;

    const ENTRANCE: &str = "level 10 options nightmare,boost,noeffect igor 70.0 139.0 speed 0.0 0.0 facing 1.0 \
        falling_from 380.0 shield 208.0 cycles 0.8 friction 0.8 dice 1662076203 letters 1 rolls 5 shake 0 0 0";

    fn route_through_an_empty_level(keys: &str) -> (Route, Level) {
        let level = Level::parse(&format!("<plateformes>{}</plateformes>", "0".repeat(500))).unwrap();
        let keys: Vec<Keys> = keys.split(' ').map(|keys| keys.parse().unwrap()).collect();
        let route = follow(&keys, &Game::start(&level, ENTRANCE.parse().unwrap())).unwrap();
        (route, level)
    }

    #[test]
    fn a_bomb_that_only_slows_the_fall_is_removed() {
        let (route, level) = route_through_an_empty_level(&["- L LS LS L", &["-"; 80].join(" ")].join(" "));

        let cleaned = without_needless_bombs(route.clone(), &Game::start(&level, ENTRANCE.parse().unwrap()));

        assert_eq!(cleaned.bombs_for_nothing, 0);
        assert!(cleaned.keys.iter().all(|keys| !keys.bomb));
        assert!(cleaned.frames() < route.frames());
    }

    #[test]
    fn the_other_keys_stay() {
        let (route, level) = route_through_an_empty_level(&["- L LS LS L", &["-"; 80].join(" ")].join(" "));

        let cleaned = without_needless_bombs(route, &Game::start(&level, ENTRANCE.parse().unwrap()));

        assert_eq!(cleaned.keys[1..5], ["L".parse().unwrap(); 4]);
    }

    #[test]
    fn checkpoints_preserve_every_accepted_mutation_and_the_search_dice() {
        let (route, level) = route_through_an_empty_level(&["- L LS LS L", &["-"; 80].join(" ")].join(" "));
        let start = Game::start(&level, ENTRANCE.parse().unwrap());
        for seed in [1, 123, 789] {
            for tries in 1..=100 {
                let mut expected = Dice::with_state(seed);
                let reference = improve_from_start(&route, &start, &mut expected, tries);
                let mut dice = Dice::with_state(seed);
                let actual = improve_from_checkpoints(&route, &start, &mut dice, tries);
                assert_eq!(actual, reference);
                assert_eq!(dice, expected);
            }
        }
    }
}
