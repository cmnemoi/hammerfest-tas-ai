//! The language of the tests.

mod recording;

use fast_game::{Arrival, Clock, Game, Keys, Level, Outcome, Position, Velocity};
use recording::Recording;
use std::path::Path;

/// The game keeps 15 digits, and the recordings 9 decimals.
const TOLERANCE: f64 = 1e-6;
const LEVEL_10: &str = "../hammerfest-tas/games/hammerfest-deluxe/src/levels/adventure/level010.lvl";
const LONGEST_FALL_IN_FRAMES: usize = 200;

/// A scene of the real game, played again by the fast game.
pub struct Replay {
    real: Recording,
    igor_positions: Vec<Position>,
    outcome: Outcome,
}

/// Plays the keys of a recording of level 10, from the state in which the record route enters it.
pub fn replay_of(name: &str) -> Replay {
    let real = Recording::load(name);
    let level = Level::load(Path::new(LEVEL_10)).expect("run git submodule update --init --recursive");
    let mut game = Game::start(&level, arrival_on_level_10(), clock_on_level_10());
    let mut igor_positions = Vec::new();
    for &keys in &real.keys {
        game.play(keys);
        if game.outcome() != Outcome::Playing {
            break;
        }
        igor_positions.push(game.igor_position());
    }
    Replay { real, igor_positions, outcome: game.outcome() }
}

fn arrival_on_level_10() -> Arrival {
    Arrival { position: Position { x: 70.0, y: 139.0 }, velocity: Velocity { x: 0.0, y: 0.0 } }
}

fn clock_on_level_10() -> Clock {
    Clock::entering_a_level(0.800_328_458_614_617, 0.800_746_282_009_275)
}

impl Replay {
    pub fn igor_moves_like_in_the_real_game(&self) {
        for (frame, (real, fast)) in self.real.igor_positions.iter().zip(&self.igor_positions).enumerate() {
            let gap = real.distance_to(*fast);
            assert!(gap < TOLERANCE, "frame {frame}: Igor is at {fast:?} instead of {real:?}");
        }
        assert_eq!(self.outcome, self.real.outcome);
        assert_eq!(self.igor_positions.len(), self.real.igor_positions.len(), "frames played by Igor");
    }

    pub fn igor_dies(&self) {
        assert_eq!(self.outcome, Outcome::Died);
    }
}

pub struct EmptyLevel {
    outcome: Outcome,
}

pub fn level_without_enemies() -> EmptyLevel {
    EmptyLevel { outcome: Outcome::Playing }
}

impl EmptyLevel {
    pub fn igor_falls_until_the_end(&mut self) {
        let level = Level::parse(&format!("<plateformes>{}</plateformes>", "0".repeat(500))).unwrap();
        let mut game = Game::start(&level, arrival_on_level_10(), clock_on_level_10());
        for _ in 0..LONGEST_FALL_IN_FRAMES {
            game.play(Keys::default());
            self.outcome = game.outcome();
            if self.outcome != Outcome::Playing {
                return;
            }
        }
    }

    pub fn igor_has_left(&self) {
        assert_eq!(self.outcome, Outcome::Left);
    }
}
