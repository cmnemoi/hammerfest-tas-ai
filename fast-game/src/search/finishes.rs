//! Other ends of a route, so that Igor enters the next level at another place or with other dice.

use std::collections::{HashMap, HashSet};

use super::{CHOICES, Route};
use crate::entrance::Entrance;
use crate::game::{Game, Outcome};
use crate::geometry::Position;
use crate::keys::Keys;
use crate::level::Level;

const FRAMES_CHANGED: usize = 40;
const MOST_FRAMES_LOST: usize = 20;

struct Exit {
    route: Route,
    x: f64,
    dice: u32,
}

impl Exit {
    fn of(game: &Game, keys: Vec<Keys>) -> Exit {
        Exit { route: Route::ending_like(game, keys), x: game.igor_position().x, dice: game.dice() }
    }

    fn state(&self) -> (u64, u32) {
        (self.x.to_bits(), self.dice)
    }

    fn column(&self) -> i32 {
        Position { x: self.x, y: 0.0 }.column()
    }
}

/// The quickest way to each other exit, from the quickest one. The first ones are in different columns.
pub fn finish_otherwise(route: &[Keys], level: &Level, entrance: Entrance) -> Vec<Route> {
    let frames_unchanged = route.len().saturating_sub(FRAMES_CHANGED);
    let mut game = Game::start(level, entrance);
    route[..frames_unchanged].iter().for_each(|&keys| game.play(keys));
    let mut exits = Vec::new();
    for frame in frames_unchanged..route.len() {
        let frames_left = route.len() + MOST_FRAMES_LOST - frame;
        exits.extend(CHOICES.iter().filter_map(|choice| {
            let held = choice.parse().unwrap_or_default();
            leave_with_the_same_keys_held(&route[..frame], &game, held, frames_left)
        }));
        game.play(route[frame]);
    }
    let usual_exit = Exit::of(&game, route.to_vec()).state();
    exits.retain(|exit| exit.state() != usual_exit || exit.route.frames() < route.len());
    exits.sort_by_key(|exit| exit.route.rank());
    let mut known = HashSet::new();
    exits.retain(|exit| known.insert(exit.state()));
    one_column_after_the_other(exits)
}

fn leave_with_the_same_keys_held(
    before: &[Keys],
    game: &Game,
    held: Keys,
    most_frames: usize,
) -> Option<Exit> {
    let mut game = game.clone();
    let mut keys = before.to_vec();
    while game.outcome() == Outcome::Playing && keys.len() < before.len() + most_frames {
        game.play(held);
        keys.push(held);
    }
    (game.outcome() == Outcome::Left).then(|| Exit::of(&game, keys))
}

/// The first exit of each column, then the second ones, and so on.
fn one_column_after_the_other(exits: Vec<Exit>) -> Vec<Route> {
    let mut exits_before_in_the_column: HashMap<i32, usize> = HashMap::new();
    let mut turns: Vec<(usize, Route)> = exits
        .into_iter()
        .map(|exit| {
            let turn = exits_before_in_the_column.entry(exit.column()).or_default();
            *turn += 1;
            (*turn, exit.route)
        })
        .collect();
    turns.sort_by_key(|&(turn, _)| turn);
    turns.into_iter().map(|(_, route)| route).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const ENTRANCE: &str = "level 10 options nightmare,boost,noeffect igor 200.0 139.0 speed 0.0 0.0 facing 1.0 \
        falling_from 380.0 shield 208.0 cycles 0.8 friction 0.8 dice 1662076203 letters 1 rolls 5 shake 0 0 0";

    fn empty_level() -> Level {
        Level::parse(&format!("<plateformes>{}</plateformes>", "0".repeat(500))).unwrap()
    }

    fn leave(keys: &[Keys]) -> (usize, Position) {
        let level = empty_level();
        let mut game = Game::start(&level, ENTRANCE.parse().unwrap());
        let frames = keys.iter().take_while(|&&keys| {
            game.play(keys);
            game.outcome() == Outcome::Playing
        });
        let frames = frames.count() + 1;
        assert_eq!(game.outcome(), Outcome::Left);
        (frames, game.igor_position())
    }

    fn falling_straight() -> Vec<Keys> {
        let (frames, _) = leave(&[Keys::default(); 400]);
        vec![Keys::default(); frames]
    }

    fn other_finishes(route: &[Keys]) -> Vec<Route> {
        finish_otherwise(route, &empty_level(), ENTRANCE.parse().unwrap())
    }

    #[test]
    fn each_finish_leaves_the_level_on_its_last_frame() {
        let routes = other_finishes(&falling_straight());

        assert_ne!(routes, []);
        for route in routes {
            assert_eq!(leave(&route.keys).0, route.frames());
        }
    }

    #[test]
    fn each_finish_leaves_the_level_elsewhere() {
        let route = falling_straight();

        let mut places: Vec<u64> =
            other_finishes(&route).iter().map(|finish| leave(&finish.keys).1.x.to_bits()).collect();
        places.push(leave(&route).1.x.to_bits());

        let different: HashSet<u64> = places.iter().copied().collect();
        assert_eq!(different.len(), places.len());
    }

    #[test]
    fn the_first_finishes_are_in_different_columns() {
        let columns: Vec<i32> = other_finishes(&falling_straight())
            .iter()
            .map(|finish| leave(&finish.keys).1.cell().column)
            .collect();

        let every_column: HashSet<i32> = columns.iter().copied().collect();
        let first_ones: HashSet<i32> = columns.iter().copied().take(every_column.len()).collect();
        assert!(every_column.len() > 3);
        assert_eq!(first_ones, every_column);
    }

    #[test]
    fn the_quickest_way_to_an_exit_is_kept() {
        let mut slow: Vec<Keys> = falling_straight();
        slow.splice(slow.len() - 10.., vec!["S".parse().unwrap(); 30]);
        let (frames, _) = leave(&slow);
        slow.truncate(frames);

        let routes = other_finishes(&slow);

        assert!(routes.iter().any(|route| route.frames() < slow.len()));
    }

    #[test]
    fn a_route_that_stays_in_the_level_has_no_other_finish_on_the_first_frames() {
        assert_eq!(other_finishes(&falling_straight()[..1]), []);
    }
}
