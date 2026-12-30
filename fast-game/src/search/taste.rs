//! How good a game looks before it is over. These guesses only guide the search: a route counts
//! only once it has left the level.

use super::paths::Paths;
use crate::bomb::{Bomb, BombKind};
use crate::dice::Dice;
use crate::enemy::Condition;
use crate::game::Game;
use crate::geometry::{CELL_SIZE, Cell, Position, ROWS};

/// The dying fall through the floors.
const FRAMES_PER_CELL_OF_FALL: f64 = 3.0;
/// Below the last cells nothing stops Igor: he leaves the level, or dies if it is too early.
const POINT_OF_NO_RETURN: f64 = ROWS as f64 * CELL_SIZE;
const FATAL: f64 = 1000.0;

/// How many frames each thing left to do seems to take.
#[derive(Clone, Copy, Debug)]
pub struct Taste {
    pub frames_between_choices: usize,
    frames_to_freeze: f64,
    frames_to_push: f64,
    part_of_the_walk: f64,
    part_of_the_descent: f64,
    /// Whether to go to the enemies rather than to wait for them near a bomb.
    counts_bombs_as_threats: bool,
}

impl Taste {
    pub fn pick(dice: &mut Dice) -> Taste {
        let mut between = |least: i32, most: i32| least + dice.roll(most - least + 1);
        Taste {
            frames_between_choices: between(3, 8) as usize,
            frames_to_freeze: f64::from(between(20, 120)),
            frames_to_push: f64::from(between(5, 60)),
            part_of_the_walk: f64::from(between(10, 100)) / 100.0,
            part_of_the_descent: f64::from(between(20, 100)) / 100.0,
            counts_bombs_as_threats: between(0, 1) == 1,
        }
    }

    pub fn frames_to_go(&self, game: &Game, paths: &Paths) -> f64 {
        let igor = game.igor_position();
        let enemies =
            || game.enemies().iter().filter_map(|enemy| Some((enemy.condition(), enemy.position()?)));
        let work: f64 =
            enemies().map(|(condition, place)| self.frames_of_work_on(condition, place, game, paths)).sum();
        let last_fall = enemies()
            .map(|(condition, place)| match condition {
                Condition::Dying => f64::from(ROWS as i32 - place.cell().row) * FRAMES_PER_CELL_OF_FALL,
                _ => paths.frames_to_fall_out(place.cell()),
            })
            .fold(0.0, f64::max);
        if work == 0.0 {
            last_fall.max(paths.frames_to_fall_out(igor.cell()))
        } else if igor.y > POINT_OF_NO_RETURN {
            FATAL + work + last_fall
        } else {
            work + last_fall
        }
    }

    fn frames_of_work_on(&self, condition: Condition, place: Position, game: &Game, paths: &Paths) -> f64 {
        let descent =
            paths.frames_to_be_blown_out(place.cell(), game.igor_bombs()) * self.part_of_the_descent;
        match condition {
            Condition::Dying => 0.0,
            Condition::Frozen { .. } => self.frames_to_push + descent,
            Condition::Knocked { .. } => self.frames_to_push + self.frames_to_freeze / 2.0 + descent,
            Condition::Healthy => {
                let walk = self.nearest_threat(place, game, paths) * self.part_of_the_walk;
                self.frames_to_push + self.frames_to_freeze + walk + descent
            }
        }
    }

    fn nearest_threat(&self, enemy: Position, game: &Game, paths: &Paths) -> f64 {
        let bombs = game.bombs().iter().filter(|_| self.counts_bombs_as_threats).map(Bomb::position);
        let frames = bombs
            .chain([game.igor_position()])
            .map(|threat| paths.frames_to_walk(threat.cell(), enemy.cell()));
        frames.fold(f64::INFINITY, f64::min)
    }
}

/// Games in which Igor is at the same place and the enemies are in the same state.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Resemblance {
    igor: Cell,
    enemies: Vec<(Option<Cell>, u8)>,
    bombs: usize,
    igor_bombs: BombKind,
}

pub fn resemblance(game: &Game) -> Resemblance {
    let state = |condition: Condition| match condition {
        Condition::Healthy => 0,
        Condition::Frozen { .. } => 1,
        Condition::Knocked { .. } => 2,
        Condition::Dying => 3,
    };
    Resemblance {
        igor: game.igor_position().cell(),
        enemies: game
            .enemies()
            .iter()
            .map(|enemy| (enemy.position().map(Position::cell), state(enemy.condition())))
            .collect(),
        bombs: game.bombs().len(),
        igor_bombs: game.igor_bombs(),
    }
}
