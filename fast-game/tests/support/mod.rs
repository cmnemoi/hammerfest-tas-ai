//! The language of the tests: scenes of the real game, played again by the fast game.

mod recording;

use fast_game::{Arrival, Clock, Game, Level, Position, Velocity};
use recording::{Moment, Recording};
use std::path::Path;

/// The game keeps 15 digits, and the recordings 9 decimals.
const TOLERANCE: f64 = 1e-6;
const LEVEL_10: &str = "../hammerfest-tas/games/hammerfest-deluxe/src/levels/adventure/level010.lvl";

pub struct Replay {
    real: Vec<Moment>,
    fast: Vec<Moment>,
}

/// Plays the keys of a recording of level 10, from the state in which the record route enters it.
pub fn replay_of(name: &str) -> Replay {
    let recording = Recording::load(name);
    let level = Level::load(Path::new(LEVEL_10)).expect("run git submodule update --init --recursive");
    let mut game = Game::start(&level, arrival_on_level_10(), clock_on_level_10());
    let mut fast = Vec::new();
    for keys in recording.keys {
        game.play(keys);
        fast.push(Moment::of(&game));
    }
    Replay { real: recording.moments, fast }
}

fn arrival_on_level_10() -> Arrival {
    Arrival { position: Position { x: 70.0, y: 139.0 }, velocity: Velocity { x: 0.0, y: 0.0 } }
}

fn clock_on_level_10() -> Clock {
    Clock::entering_a_level(0.800_328_458_614_617, 0.800_746_282_009_275)
}

impl Replay {
    pub fn igor_moves_like_in_the_real_game(&self) {
        for (frame, (real, fast)) in self.real.iter().zip(&self.fast).enumerate() {
            let gap = real.igor.distance_to(fast.igor);
            assert!(gap < TOLERANCE, "frame {frame}: Igor is at {:?} instead of {:?}", fast.igor, real.igor);
        }
        assert_eq!(self.fast.len(), self.real.len(), "the fast game does not last as long");
    }
}
