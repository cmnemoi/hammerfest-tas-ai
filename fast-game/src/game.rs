use crate::clock::Clock;
use crate::geometry::Position;
use crate::igor::{Arrival, Igor};
use crate::keys::Keys;
use crate::level::Level;

#[derive(Clone, Debug)]
pub struct Game<'level> {
    level: &'level Level,
    clock: Clock,
    igor: Igor,
}

impl<'level> Game<'level> {
    pub fn start(level: &'level Level, arrival: Arrival, clock: Clock) -> Game<'level> {
        Game { level, clock, igor: Igor::arriving(arrival) }
    }

    /// Plays one frame.
    pub fn play(&mut self, keys: Keys) {
        self.clock.tick();
        self.igor.obey(keys, self.clock);
        self.igor.body.advance(self.level, self.clock);
    }

    pub fn igor_position(&self) -> Position {
        self.igor.body.position
    }
}
