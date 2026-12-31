pub const CYCLES_PER_SECOND: f64 = 32.0;
const SECONDS_PER_FRAME: f64 = 0.025;
const SMOOTHING: f64 = 0.95;
const CYCLES_PER_FRAME_OF_SLOW_TIME: f64 = 0.3;

/// The game counts time in cycles, and smooths how many of them each frame lasts.
///
/// It starts at 1 cycle per frame and slowly settles at 0.8, so the first seconds of a run
/// are not played exactly like the rest.
#[derive(Clone, Copy, Debug)]
pub struct Clock {
    cycles_per_frame: f64,
    /// Slow motion does not disturb it.
    smoothed_cycles_per_frame: f64,
    cycles_per_frame_for_friction: f64,
    frictions: Frictions,
    has_just_entered_the_level: bool,
    cycles_of_slow_time: f64,
}

/// What slows a body down.
#[derive(Clone, Copy, Debug)]
pub enum Friction {
    Ground,
    /// Pineapples slide less than the others.
    GroundUnderPineapples,
    AirAcross,
    AirDown,
    /// For what stops: Igor without keys, a splinter that hardly bounces.
    Braking,
}

impl Friction {
    const ALL: [Friction; 5] = [
        Friction::Ground,
        Friction::GroundUnderPineapples,
        Friction::AirAcross,
        Friction::AirDown,
        Friction::Braking,
    ];

    /// What remains of a speed after one cycle.
    fn per_cycle(self) -> f64 {
        match self {
            Friction::Ground => 0.97,
            Friction::GroundUnderPineapples => 0.9,
            Friction::AirAcross => 0.93,
            Friction::AirDown => 0.86,
            Friction::Braking => 0.7,
        }
    }
}

/// What remains of a speed after one frame. Powers are slow, and the clock soon stops changing.
type Frictions = [f64; Friction::ALL.len()];

fn frictions(cycles: f64) -> Frictions {
    Friction::ALL.map(|friction| friction.per_cycle().powf(cycles))
}

impl Clock {
    /// Between two levels the clock runs but the frictions are frozen, and the first frame of
    /// the new level still uses them.
    pub fn entering_a_level(cycles_per_frame: f64, cycles_per_frame_before_transition: f64) -> Clock {
        Clock {
            cycles_per_frame,
            smoothed_cycles_per_frame: cycles_per_frame,
            cycles_per_frame_for_friction: cycles_per_frame_before_transition,
            frictions: frictions(cycles_per_frame_before_transition),
            has_just_entered_the_level: true,
            cycles_of_slow_time: 0.0,
        }
    }

    pub fn tick(&mut self) {
        self.smoothed_cycles_per_frame = self.smoothed_cycles_per_frame * SMOOTHING
            + (1.0 - SMOOTHING) * SECONDS_PER_FRAME * CYCLES_PER_SECOND;
        self.cycles_per_frame = self.smoothed_cycles_per_frame;
        self.stay_slow();
        let friction_changes = (self.cycles_per_frame_for_friction - self.cycles_per_frame).abs() > 0.0;
        if friction_changes && !self.has_just_entered_the_level {
            self.cycles_per_frame_for_friction = self.cycles_per_frame;
            self.frictions = frictions(self.cycles_per_frame);
        }
        self.has_just_entered_the_level = false;
    }

    /// The game shows the death of its last boss in slow motion.
    pub fn slow_down(&mut self, cycles: f64) {
        self.cycles_of_slow_time = cycles;
    }

    fn stay_slow(&mut self) {
        if self.cycles_of_slow_time <= 0.0 {
            return;
        }
        self.cycles_of_slow_time -= self.cycles_per_frame;
        if self.cycles_of_slow_time > 0.0 {
            self.cycles_per_frame = CYCLES_PER_FRAME_OF_SLOW_TIME;
        }
    }

    pub fn cycles_per_frame(self) -> f64 {
        self.cycles_per_frame
    }

    /// What remains of a speed after one frame.
    pub fn friction(&self, friction: Friction) -> f64 {
        self.frictions[friction as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAMES_OF_THE_SLOW_DEATH_OF_THE_BOSS: usize = 80;
    /// The one of the real game after a few minutes, down to the last digit.
    const USUAL_CYCLES_PER_FRAME: f64 = 0.800_000_000_000_001;

    #[test]
    fn slow_motion_lasts_as_long_as_at_the_usual_speed_then_stops_at_once() {
        let mut clock = Clock::entering_a_level(USUAL_CYCLES_PER_FRAME, USUAL_CYCLES_PER_FRAME);

        clock.slow_down(2.0 * CYCLES_PER_SECOND);
        let cycles: Vec<f64> = (0..=FRAMES_OF_THE_SLOW_DEATH_OF_THE_BOSS)
            .map(|_| {
                clock.tick();
                clock.cycles_per_frame()
            })
            .collect();

        let slow_frames = cycles.iter().take_while(|&&cycles| cycles < USUAL_CYCLES_PER_FRAME / 2.0).count();
        assert_eq!(slow_frames, FRAMES_OF_THE_SLOW_DEATH_OF_THE_BOSS - 1);
        assert!((cycles[slow_frames] - USUAL_CYCLES_PER_FRAME).abs() < 1e-9);
    }
}
