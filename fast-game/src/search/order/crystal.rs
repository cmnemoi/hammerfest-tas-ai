//! The big crystal appears above the middle of the screen when the last enemy dies, then falls.

use super::deaths::Deaths;
use super::evolution::{Attempt, Peak};
use crate::game::{Game, Outcome};
use crate::geometry::Position;
use crate::keys::Keys;

const COLUMN: f64 = 200.0;
/// The middle of what Igor must touch, at the frame where the last enemy dies.
const HEIGHT_AT_FIRST: f64 = -20.0;
const FALL_PER_FRAME: f64 = 4.0;
/// Half a pixel less than in the real game, where the crystal is not exactly there.
pub const REACH: f64 = 49.5;
const MERIT_OF_THE_CRYSTAL: f64 = 100_000.0;
const COST_OF_A_FRAME: f64 = 10.0;

/// Finishes an order, then takes its crystal as soon as possible.
#[derive(Clone, Debug)]
pub struct CrystalCatch<'level> {
    pub game: Game<'level>,
    pub is_caught: bool,
    deaths: Deaths,
    frames: usize,
    frames_since_the_last_death: Option<usize>,
    peak: Peak,
}

impl<'level> CrystalCatch<'level> {
    pub fn after(game: Game<'level>) -> CrystalCatch<'level> {
        CrystalCatch {
            game,
            is_caught: false,
            deaths: Deaths::default(),
            frames: 0,
            frames_since_the_last_death: None,
            peak: Peak::NONE,
        }
    }
}

impl Attempt for CrystalCatch<'_> {
    fn play(&mut self, keys: Keys) {
        self.game.play(keys);
        self.frames += 1;
        self.deaths.look_at(&self.game);
        self.frames_since_the_last_death = match self.frames_since_the_last_death {
            Some(frames) => Some(frames + 1),
            None => self.game.is_clear().then_some(0),
        };
        let Some(frames) = self.frames_since_the_last_death.filter(|_| !self.is_over()) else { return };
        let distance = crystal_after(frames).distance_to(self.game.igor_position());
        if distance < REACH {
            self.is_caught = true;
            self.peak.rise_to(MERIT_OF_THE_CRYSTAL - COST_OF_A_FRAME * self.frames as f64, self.frames);
        } else {
            self.peak.rise_to(-distance, self.frames);
        }
    }

    fn is_over(&self) -> bool {
        self.is_caught || !self.deaths.are_in_order() || self.game.outcome() != Outcome::Playing
    }

    fn peak(&self) -> Peak {
        self.peak
    }
}

/// So many frames after the death of the last enemy.
pub fn crystal_after(frames: usize) -> Position {
    Position { x: COLUMN, y: HEIGHT_AT_FIRST + FALL_PER_FRAME * frames as f64 }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::search::order::the_order_in_the_real_game::{keys_played, start};

    fn play(keys: &[Keys]) -> CrystalCatch<'static> {
        let mut attempt = CrystalCatch::after(start());
        for &keys in keys {
            attempt.play(keys);
        }
        attempt
    }

    #[test]
    fn igor_takes_the_crystal_at_the_same_frame_as_in_the_real_game() {
        let attempt = play(&keys_played());

        assert!(attempt.is_caught);
        assert_eq!(attempt.peak().frames, 632);
    }

    #[test]
    fn igor_must_go_to_the_crystal() {
        let the_strawberry_is_on_her_way = 580;
        let mut keys = keys_played();
        keys[the_strawberry_is_on_her_way..].fill(Keys::default());

        let attempt = play(&keys);

        assert!(!attempt.is_caught);
        assert!(attempt.peak().merit < 0.0);
    }
}
