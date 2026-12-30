use crate::clock::Clock;
use crate::entrance::Entrance;
use crate::geometry::Position;
use crate::igor::Igor;
use crate::keys::Keys;
use crate::level::Level;

const BOTTOM_OF_THE_SCREEN: f64 = 550.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Playing,
    /// Igor fell out of the level after its last enemy.
    Left,
    Died,
}

#[derive(Clone, Debug)]
pub struct Game<'level> {
    level: &'level Level,
    clock: Clock,
    igor: Igor,
}

impl<'level> Game<'level> {
    pub fn start(level: &'level Level, entrance: Entrance) -> Game<'level> {
        let clock = Clock::entering_a_level(
            entrance.cycles_per_frame,
            entrance.cycles_per_frame_before_transition,
        );
        Game { level, clock, igor: Igor::entering(entrance.position, entrance.velocity) }
    }

    /// Plays one frame.
    pub fn play(&mut self, keys: Keys) {
        self.clock.tick();
        self.igor.obey(keys, self.clock);
        self.igor.body.advance(self.level, self.clock);
    }

    pub fn outcome(&self) -> Outcome {
        if self.igor.body.position.y < BOTTOM_OF_THE_SCREEN {
            Outcome::Playing
        } else if self.level.enemies().is_empty() {
            Outcome::Left
        } else {
            Outcome::Died
        }
    }

    pub fn igor_position(&self) -> Position {
        self.igor.body.position
    }
}
