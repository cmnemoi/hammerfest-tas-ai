//! The way to a place, in a level full of enemies, when it asks for exact jumps and bombs kept for later.
//!
//! An exploration keeps the most promising games, and may forget the only one that gets there. Here every place
//! is visited, from the closest to the goal, as `Footsteps` does without the enemies.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet};

use super::footsteps::{
    FRAMES_PER_MOVE, MOVES, MOVES_IN_THE_AIR, has_all_his_bombs, lifts_from, once_his_bombs_have_exploded,
    place_of, rounded_state,
};
use crate::bomb::BombKind;
use crate::game::{Game, Outcome};
use crate::keys::Keys;
use crate::search::history::History;

const TRIES_IN_A_PLACE: usize = 200;
const MOST_MOVES: usize = 400_000;
/// Going straight to the goal finds a way ten times sooner, and this way is hardly longer.
const WEIGHT_OF_THE_FRAMES_LEFT: f64 = 5.0;

pub struct Errand<'errand> {
    pub is_done: &'errand dyn Fn(&Game) -> bool,
    /// About how long Igor still needs.
    pub frames_left: &'errand dyn Fn(&Game) -> f64,
    pub longest: usize,
    pub ways_wanted: usize,
}

impl Errand<'_> {
    /// Each with all its keys from the start of the level.
    pub fn run<'level>(&self, game: Game<'level>, first_keys: &[Keys]) -> Vec<(Game<'level>, Vec<Keys>)> {
        let mut found = Vec::new();
        let mut known = HashSet::new();
        let mut tries: HashMap<usize, usize> = HashMap::new();
        let mut walks = vec![Some((game, History::of(first_keys)))];
        let mut to_visit = BinaryHeap::from([Reverse((0, 0))]);
        while let Some(Reverse((_, walk))) = to_visit.pop() {
            let Some((game, history)) = walks[walk].take() else { continue };
            for (next, history) in strides(&game, &history) {
                let is_over =
                    next.outcome() != Outcome::Playing || history.frames() > first_keys.len() + self.longest;
                if is_over || !known.insert(rounded_state(&next)) {
                    continue;
                }
                if (self.is_done)(&next) {
                    found.push((next, history.to_keys()));
                    if found.len() == self.ways_wanted {
                        return found;
                    }
                    continue;
                }
                let tries = tries.entry(place_of(&next)).or_default();
                if *tries < TRIES_IN_A_PLACE && walks.len() < MOST_MOVES {
                    *tries += 1;
                    let frames_left = WEIGHT_OF_THE_FRAMES_LEFT * (self.frames_left)(&next);
                    let estimate = history.frames() + frames_left as usize;
                    to_visit.push(Reverse((estimate, walks.len())));
                    walks.push(Some((next, history)));
                }
            }
        }
        found
    }
}

fn strides<'level>(game: &Game<'level>, history: &History) -> Vec<(Game<'level>, History)> {
    let moves = if game.igor_stands() { MOVES } else { MOVES_IN_THE_AIR };
    let mut strides: Vec<(Game, History)> = moves
        .iter()
        .filter_map(|keys| keys.parse::<Keys>().ok())
        .map(|keys| {
            let mut next = game.clone();
            (0..FRAMES_PER_MOVE).for_each(|_| next.play(keys));
            (next, history.then(keys, FRAMES_PER_MOVE))
        })
        .collect();
    let mut waits = Vec::new();
    if game.igor_stands() && game.bombs_of_igor().next().is_some() {
        waits.push(once_his_bombs_have_exploded(game));
    }
    if game.igor_bombs() == BombKind::Red && game.igor_stands() && has_all_his_bombs(game) {
        waits.extend(lifts_from(game));
    }
    strides.extend(waits.into_iter().map(|(next, keys)| {
        let history = keys.into_iter().fold(history.clone(), |history, keys| history.then(keys, 1));
        (next, history)
    }));
    strides
}

#[cfg(test)]
mod tests {
    use super::super::Tricks;
    use super::super::scouting::Scouting;
    use super::*;
    use crate::geometry::{COLUMNS, ROWS};
    use crate::level::Level;

    const FLOOR: i32 = 10;
    const ENTRANCE: &str = "level 1 options - igor 70.0 139.0 speed 0.0 0.0 facing 1.0 falling_from - shield 0.0 cycles 0.8 friction 0.8 dice 1 letters 0 rolls 0 shake 0.0 0.0 0.0 bombs_at_once 3";

    /// Igor enters on its left. The black bombs are on its right.
    fn corridor(has_a_wall: bool) -> Level {
        let symbol = |column: i32, row: i32| match (column, row) {
            (_, FLOOR | 5 | 6) => '1',
            (10, _) if has_a_wall => '1',
            (17, 9) => 'A',
            _ => '0',
        };
        let tiles: String = (0..COLUMNS as i32)
            .flat_map(|column| (0..ROWS as i32).map(move |row| symbol(column, row)))
            .collect();
        Level::parse(&format!("<rayons><r name=\"noir\"/></rayons><plateformes>{tiles}</plateformes>"))
            .unwrap()
    }

    fn ways_to_the_black_bombs(level: &Level, longest: usize) -> Vec<(Game<'_>, Vec<Keys>)> {
        let entrance = ENTRANCE.parse().unwrap();
        let scouting = Scouting::of(level, entrance, Tricks::NONE);
        let errand = Errand {
            is_done: &|game| game.igor_bombs() == BombKind::Black,
            frames_left: &|game| scouting.frames_to_get(BombKind::Black, game),
            longest,
            ways_wanted: 2,
        };
        errand.run(Game::start(level, entrance), &[])
    }

    #[test]
    fn igor_comes_back_with_the_bombs_that_he_was_sent_for() {
        let level = corridor(false);

        let ways = ways_to_the_black_bombs(&level, 200);

        assert_eq!(ways.len(), 2);
        for (_, keys) in ways {
            let mut game = Game::start(&level, ENTRANCE.parse().unwrap());
            for &keys in &keys {
                game.play(keys);
            }
            assert_eq!(game.igor_bombs(), BombKind::Black);
        }
    }

    #[test]
    fn igor_gives_up_when_it_would_take_too_long() {
        assert!(ways_to_the_black_bombs(&corridor(false), 20).is_empty());
    }

    #[test]
    fn igor_gives_up_behind_a_wall() {
        assert!(ways_to_the_black_bombs(&corridor(true), 200).is_empty());
    }
}
