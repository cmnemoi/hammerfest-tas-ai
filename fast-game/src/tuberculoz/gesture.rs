//! How long the boss takes to do things: measured in the real game.

/// The other gestures have no end, or nothing happens at their end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gesture {
    Arriving,
    Turning,
    Landing,
    ThrowingBombs,
    PreparingTheCharge,
    Recovering,
    Other,
}

impl Gesture {
    fn pictures(self) -> Option<usize> {
        match self {
            Gesture::Arriving => Some(226),
            Gesture::Turning => Some(7),
            Gesture::Landing => Some(8),
            Gesture::ThrowingBombs => Some(44),
            Gesture::PreparingTheCharge => Some(12),
            Gesture::Recovering => Some(14),
            Gesture::Other => None,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Playing {
    gesture: Gesture,
    picture: usize,
    /// The part of the next picture that has already gone by.
    progress: f64,
}

impl Playing {
    pub fn from_the_start(gesture: Gesture) -> Playing {
        Playing { gesture, picture: 1, progress: 0.0 }
    }

    pub fn change_to(&mut self, gesture: Gesture) {
        *self = Playing::from_the_start(gesture);
    }

    /// Gives the gesture that has just ended, if it has.
    pub fn animate(&mut self, cycles: f64) -> Option<Gesture> {
        let pictures = self.gesture.pictures()?;
        self.progress += cycles;
        while self.progress >= 1.0 {
            if self.picture == pictures {
                return Some(self.gesture);
            }
            self.picture += 1;
            self.progress -= 1.0;
        }
        None
    }

    /// None if the gesture never ends.
    pub fn cycles_left(&self) -> Option<f64> {
        let pictures = self.gesture.pictures()?;
        Some((pictures + 1 - self.picture) as f64 - self.progress)
    }
}
