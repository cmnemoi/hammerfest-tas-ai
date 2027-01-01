//! Where Igor can really go, and how fast, learnt by playing the level without its fruits.
//!
//! `Paths` guesses his moves from the walls. That is enough for the levels of the game, but not for a maze of
//! teleporters, bumpers and spears in which a jump must be exact. Here Igor tries all the moves everywhere,
//! and what he does is remembered.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};

use crate::bomb::{Bomb, BombKind};
use crate::entrance::Entrance;
use crate::game::{Game, Outcome};
use crate::geometry::{COLUMNS, Cell, ROWS};
use crate::keys::Keys;
use crate::level::Level;

pub const MOVES: [&str; 6] = ["-", "L", "R", "U", "LU", "RU"];
/// A bomb dropped in the air lifts Igor a little.
pub const MOVES_IN_THE_AIR: [&str; 6] = ["-", "L", "R", "S", "LS", "RS"];
pub const FRAMES_PER_MOVE: usize = 3;
/// Igor tries his moves again in a cell only when he comes there otherwise.
const TRIES_IN_A_PLACE: usize = 200;
const SPEEDS_OF_A_RISE: usize = 8;
const WIDTH_OF_A_SPEED: f64 = 1.5;
/// The bombs already dropped: none, one, two, and three or more.
const HANDS_WITH_BOMBS: usize = 4;
const DISARMED: usize = HANDS_WITH_BOMBS;
const HANDS: usize = HANDS_WITH_BOMBS + 1;
const WAYS_TO_BE_IN_A_CELL: usize = Gait::COUNT * HANDS;
const LONGEST_WALK: usize = 1300;
const FRAMES_TO_CHANGE_GAIT: u32 = 1;
const FRAMES_TO_CROSS_A_CELL: u32 = 5;
const FRAMES_TO_CROSS_A_CELL_UP_OR_DOWN: u32 = 2;
const FRAMES_IN_THE_AIR_BEFORE_A_LIFT: [usize; 5] = [0, 1, 3, 6, 10];
const CYCLES_PER_FRAME: f64 = 0.8;
const FRAMES_OF_A_FUSE: usize = 62;
const PLACES: usize = ROWS * COLUMNS * WAYS_TO_BE_IN_A_CELL;

/// How Igor moves in a cell. Whoever rises slowly will not reach the same cells as whoever has just jumped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Gait {
    Standing,
    Falling,
    Rising(usize),
}

impl Gait {
    const COUNT: usize = 2 + SPEEDS_OF_A_RISE;

    fn of(game: &Game) -> Gait {
        let speed = game.igor_velocity().y;
        if game.igor_stands() {
            Gait::Standing
        } else if speed >= 0.0 {
            Gait::Falling
        } else {
            Gait::Rising(((-speed / WIDTH_OF_A_SPEED) as usize).min(SPEEDS_OF_A_RISE - 1))
        }
    }

    fn rank(self) -> usize {
        match self {
            Gait::Standing => 0,
            Gait::Falling => 1,
            Gait::Rising(speed) => 2 + speed,
        }
    }
}

/// Without bombs, he would have to go and get some before he comes back to the fruits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arrival {
    WithBombs,
    EvenDisarmed,
}

pub struct Footsteps {
    /// For each place, those from which Igor comes there, and in how many frames.
    origins: Vec<Vec<(usize, u32)>>,
}

impl Footsteps {
    pub fn learn(level: &Level, entrance: Entrance) -> Footsteps {
        let level = level.without_its_fruits();
        let mut origins: Vec<HashMap<usize, u32>> = vec![HashMap::new(); PLACES];
        let mut tries = vec![0; PLACES];
        let mut known = HashSet::new();
        let mut walks = VecDeque::from([(Game::start(&level, entrance), 0)]);
        while let Some((game, frames)) = walks.pop_front() {
            let mut endings = Vec::new();
            let moves = if game.igor_stands() { MOVES } else { MOVES_IN_THE_AIR };
            for keys in moves.iter().filter_map(|keys| keys.parse::<Keys>().ok()) {
                let mut next = game.clone();
                for _ in 0..FRAMES_PER_MOVE {
                    let before = place_of(&next);
                    next.play(keys);
                    if next.outcome() != Outcome::Playing {
                        break;
                    }
                    if place_of(&next) != before {
                        origins[place_of(&next)].insert(before, frames_between(before, place_of(&next)));
                    }
                }
                endings.push((next, frames + FRAMES_PER_MOVE));
            }
            if game.igor_bombs() == BombKind::Red && game.igor_stands() && game.bombs().is_empty() {
                for (next, _) in
                    lifts_from(&game).into_iter().filter(|(next, _)| next.outcome() == Outcome::Playing)
                {
                    let frames_of_the_lift = FRAMES_OF_A_FUSE as u32;
                    origins[place_of(&next)].entry(place_of(&game)).or_insert(frames_of_the_lift);
                    endings.push((next, frames + FRAMES_OF_A_FUSE));
                }
            }
            if game.igor_stands() && !game.bombs().is_empty() {
                let (next, _) = once_his_bombs_have_exploded(&game);
                origins[place_of(&next)].entry(place_of(&game)).or_insert(FRAMES_OF_A_FUSE as u32);
                endings.push((next, frames + FRAMES_OF_A_FUSE));
            }
            for (next, frames) in endings {
                let place = place_of(&next);
                let goes_on = next.outcome() == Outcome::Playing && frames < LONGEST_WALK;
                if goes_on && tries[place] < TRIES_IN_A_PLACE && known.insert(rounded_state(&next)) {
                    tries[place] += 1;
                    walks.push_back((next, frames));
                }
            }
        }
        let origins = origins.into_iter().map(|origins| {
            let mut origins: Vec<(usize, u32)> = origins.into_iter().collect();
            origins.sort_unstable();
            origins
        });
        Footsteps { origins: origins.collect() }
    }

    /// For each place, how long Igor takes from there to the nearest goal, if he can.
    pub fn frames_from_each_place(&self, goals: &[Cell], arrival: Arrival) -> Vec<Option<u32>> {
        let mut frames: Vec<Option<u32>> = vec![None; PLACES];
        let mut to_visit = BinaryHeap::new();
        for goal in goals {
            let places = places_in(index_of(*goal)).filter(|&place| {
                !self.origins[place].is_empty()
                    && (arrival == Arrival::EvenDisarmed || !is_disarmed_in(place))
            });
            to_visit.extend(places.map(|place| Reverse((0, place))));
        }
        while let Some(Reverse((so_far, place))) = to_visit.pop() {
            if frames[place].is_some() {
                continue;
            }
            frames[place] = Some(so_far);
            let origins = self.origins[place].iter().filter(|&&(origin, _)| frames[origin].is_none());
            to_visit.extend(origins.map(|&(origin, step)| Reverse((so_far + step, origin))));
        }
        frames
    }

    /// For each cell, how long Igor takes from there to the nearest goal, if he can.
    pub fn frames_to(&self, goals: &[Cell], arrival: Arrival) -> Vec<Option<u32>> {
        let frames = self.frames_from_each_place(goals, arrival);
        let fastest = |ways: [usize; 2], index: usize| {
            ways.iter().filter_map(|way| frames[index * WAYS_TO_BE_IN_A_CELL + way]).min()
        };
        (0..ROWS * COLUMNS)
            .map(|index| {
                fastest([0, 1], index).or_else(|| places_in(index).filter_map(|place| frames[place]).min())
            })
            .collect()
    }
}

/// Igor can then drop three other bombs in a row.
pub fn once_his_bombs_have_exploded<'level>(game: &Game<'level>) -> (Game<'level>, Vec<Keys>) {
    let (mut next, mut played) = (game.clone(), Vec::new());
    while !next.bombs().is_empty() && next.outcome() == Outcome::Playing {
        next.play(Keys::default());
        played.push(Keys::default());
    }
    (next, played)
}

/// Igor waits on his red bomb, or jumps just before it explodes, to go higher.
pub fn lifts_from<'level>(game: &Game<'level>) -> Vec<(Game<'level>, Vec<Keys>)> {
    let drop: Keys = "S".parse().unwrap_or_default();
    let jump: Keys = "U".parse().unwrap_or_default();
    let lift = |frames_in_the_air: usize| {
        let (mut next, mut played) = (game.clone(), vec![drop]);
        next.play(drop);
        while next.bombs().iter().any(|bomb| !bomb.is_exploding()) && next.outcome() == Outcome::Playing {
            let left = next.bombs().iter().map(Bomb::fuse_left).fold(f64::INFINITY, f64::min);
            let is_time_to_jump = left / CYCLES_PER_FRAME <= frames_in_the_air as f64;
            let keys = if is_time_to_jump { jump } else { Keys::default() };
            next.play(keys);
            played.push(keys);
        }
        (next, played)
    };
    FRAMES_IN_THE_AIR_BEFORE_A_LIFT.iter().map(|&frames| lift(frames)).collect()
}

fn frames_between(origin: usize, place: usize) -> u32 {
    let (from, to) = (origin / WAYS_TO_BE_IN_A_CELL, place / WAYS_TO_BE_IN_A_CELL);
    if from == to {
        FRAMES_TO_CHANGE_GAIT
    } else if from % COLUMNS == to % COLUMNS {
        FRAMES_TO_CROSS_A_CELL_UP_OR_DOWN
    } else {
        FRAMES_TO_CROSS_A_CELL
    }
}

pub fn place_of(game: &Game) -> usize {
    let hands = if game.igor_is_disarmed() { DISARMED } else { game.bombs().len().min(HANDS_WITH_BOMBS - 1) };
    index_of(game.igor_position().cell()) * WAYS_TO_BE_IN_A_CELL + hands * Gait::COUNT + Gait::of(game).rank()
}

fn is_disarmed_in(place: usize) -> bool {
    place % WAYS_TO_BE_IN_A_CELL / Gait::COUNT == DISARMED
}

fn places_in(cell: usize) -> impl Iterator<Item = usize> {
    (0..WAYS_TO_BE_IN_A_CELL).map(move |way| cell * WAYS_TO_BE_IN_A_CELL + way)
}

/// Those who are almost at the same place at the same speed go to the same places, if the same red bombs are
/// about to lift them.
pub fn rounded_state(game: &Game) -> [i32; 7] {
    let (position, velocity) = (game.igor_position(), game.igor_velocity());
    let is_lifted = game.igor_bombs() == BombKind::Red;
    let fuses =
        game.bombs().iter().map(|bomb| if is_lifted { 1 + (bomb.fuse_left() / 4.0) as i32 } else { 1 });
    let [x, y, across, down] = [position.x / 3.0, position.y / 3.0, velocity.x * 2.0, velocity.y * 2.0]
        .map(|value| value.round() as i32);
    let bombs = game.igor_bombs() as i32;
    [
        x,
        y,
        across,
        down,
        fuses.fold(0, |fuses, fuse| fuses * 20 + fuse),
        bombs,
        i32::from(game.igor_is_disarmed()),
    ]
}

/// Who is out of the screen counts as being at its nearest edge.
pub fn index_of(cell: Cell) -> usize {
    let column = cell.column.clamp(0, COLUMNS as i32 - 1) as usize;
    let row = cell.row.clamp(0, ROWS as i32 - 1) as usize;
    row * COLUMNS + column
}

#[cfg(test)]
mod tests {
    use super::*;

    const FLOOR: i32 = 10;
    const FAR_ON_THE_LEFT: Cell = Cell { column: 3, row: FLOOR - 1 };
    const FAR_ON_THE_RIGHT: Cell = Cell { column: 16, row: FLOOR - 1 };
    const ENTRANCE: &str = "level 1 options - igor 70.0 139.0 speed 0.0 0.0 facing 1.0 falling_from - shield 0.0 cycles 0.8 friction 0.8 dice 1 letters 0 rolls 0 shake 0.0 0.0 0.0 bombs_at_once 3";

    /// A corridor between two ceilings, with what the symbols put on its way: `A` takes the bombs of Igor, `B` gives him some.
    fn footsteps_in_a_corridor(symbol: impl Fn(i32, i32) -> Option<char>) -> Footsteps {
        let plain = |row: i32| if row == FLOOR || row == FLOOR - 5 || row == FLOOR - 4 { '1' } else { '0' };
        let tiles: String = (0..COLUMNS as i32)
            .flat_map(|column| (0..ROWS as i32).map(move |row| (column, row)))
            .map(|(column, row)| symbol(column, row).unwrap_or_else(|| plain(row)))
            .collect();
        let rays = "<rayons><r name=\"nobombs\"/><r name=\"noir\"/></rayons>";
        let level = Level::parse(&format!("{rays}<plateformes>{tiles}</plateformes>")).unwrap();
        Footsteps::learn(&level, ENTRANCE.parse().unwrap())
    }

    fn frames_between_the_ends(footsteps: &Footsteps, arrival: Arrival) -> Option<u32> {
        footsteps.frames_to(&[FAR_ON_THE_RIGHT], arrival)[index_of(FAR_ON_THE_LEFT)]
    }

    #[test]
    fn igor_walks_along_a_corridor() {
        let footsteps = footsteps_in_a_corridor(|_, _| None);

        assert_eq!(
            frames_between_the_ends(&footsteps, Arrival::WithBombs),
            Some(13 * FRAMES_TO_CROSS_A_CELL)
        );
    }

    #[test]
    fn nobody_goes_through_a_wall() {
        let footsteps = footsteps_in_a_corridor(|column, _| (column == 10).then_some('1'));

        assert_eq!(frames_between_the_ends(&footsteps, Arrival::EvenDisarmed), None);
    }

    #[test]
    fn igor_who_loses_his_bombs_goes_and_gets_others_before_he_attacks() {
        let takes_bombs =
            |column: i32, row: i32| (column == 10 && row < FLOOR && row > FLOOR - 4).then_some('A');
        let gives_bombs = |column: i32, row: i32| (column == 18 && row == FLOOR - 1).then_some('B');
        let without_others = footsteps_in_a_corridor(takes_bombs);
        let with_others =
            footsteps_in_a_corridor(|column, row| takes_bombs(column, row).or(gives_bombs(column, row)));

        assert_eq!(frames_between_the_ends(&without_others, Arrival::WithBombs), None);
        assert_eq!(
            frames_between_the_ends(&without_others, Arrival::EvenDisarmed),
            Some(13 * FRAMES_TO_CROSS_A_CELL)
        );
        assert!(
            frames_between_the_ends(&with_others, Arrival::WithBombs) >= Some(17 * FRAMES_TO_CROSS_A_CELL)
        );
    }

    #[test]
    fn igor_has_all_his_bombs_again_once_they_have_exploded() {
        let level =
            Level::parse(&format!("<plateformes>{}</plateformes>", "0000000000100000000000000".repeat(20)))
                .unwrap();
        let mut game = Game::start(&level, ENTRANCE.parse().unwrap());
        ["-"; 30].into_iter().chain(["S", "-"]).for_each(|keys| game.play(keys.parse().unwrap()));
        assert_eq!(game.bombs().len(), 1);

        let (next, played) = once_his_bombs_have_exploded(&game);
        for &keys in &played {
            game.play(keys);
        }

        assert!(next.bombs().is_empty());
        assert_eq!(next.igor_position(), game.igor_position());
    }
}
