pub const CYCLES_PER_SECOND: f64 = 32.0;
const SECONDS_PER_FRAME: f64 = 0.025;
const SMOOTHING: f64 = 0.95;

/// The game counts time in cycles, and smooths how many of them each frame lasts.
///
/// It starts at 1 cycle per frame and slowly settles at 0.8, so the first seconds of a run
/// are not played exactly like the rest.
#[derive(Clone, Copy, Debug)]
pub struct Clock {
    cycles_per_frame: f64,
    cycles_per_frame_for_friction: f64,
    has_just_entered_the_level: bool,
}

impl Clock {
    /// Between two levels the clock runs but the frictions are frozen, and the first frame of
    /// the new level still uses them.
    pub fn entering_a_level(cycles_per_frame: f64, cycles_per_frame_before_transition: f64) -> Clock {
        Clock {
            cycles_per_frame,
            cycles_per_frame_for_friction: cycles_per_frame_before_transition,
            has_just_entered_the_level: true,
        }
    }

    pub fn tick(&mut self) {
        self.cycles_per_frame =
            self.cycles_per_frame * SMOOTHING + (1.0 - SMOOTHING) * SECONDS_PER_FRAME * CYCLES_PER_SECOND;
        if !self.has_just_entered_the_level {
            self.cycles_per_frame_for_friction = self.cycles_per_frame;
        }
        self.has_just_entered_the_level = false;
    }

    pub fn cycles_per_frame(self) -> f64 {
        self.cycles_per_frame
    }

    /// What remains of a speed after one frame, for a friction given per cycle.
    pub fn friction(self, per_cycle: f64) -> f64 {
        per_cycle.powf(self.cycles_per_frame_for_friction)
    }
}
