//! Shots touch the picture of Igor, so its size at each step of his animations matters.

use super::sizes::{self, Sizes};
use crate::geometry::Size;

const PICTURE_AFTER_THE_FIRST: usize = 1;
/// A long fall goes back there.
const PICTURE_OF_A_LONG_FALL: usize = 7;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gesture {
    Standing,
    Walking,
    Running,
    Jumping,
    Falling,
    Landing,
    Kicking,
    DroppingABomb,
    KnockedInTheAir,
    KnockedOnTheGround,
    GettingUp,
}

#[derive(Clone, Copy, Debug)]
pub struct Look {
    gesture: Gesture,
    picture: usize,
    /// How far the current picture is from the next one.
    progress: f64,
    /// A long fall plays on its own, one picture per frame, until its next step.
    plays_on_its_own: bool,
    /// How many times each picture of the run stayed for one more frame.
    stays: [u8; sizes::RUNNING.len()],
}

impl Look {
    pub const ENTERING: Look = Look::beginning(Gesture::Falling);

    const fn beginning(gesture: Gesture) -> Look {
        Look { gesture, picture: 0, progress: 0.0, plays_on_its_own: false, stays: [0; sizes::RUNNING.len()] }
    }

    pub fn size(&self) -> Size {
        let sizes = self.sizes();
        let (width, height) = match self.gesture {
            Gesture::Running => sizes[usize::from(self.stays[self.picture]) % sizes.len()],
            _ => sizes[self.picture],
        };
        Size { width, height }
    }

    pub fn begin(&mut self, gesture: Gesture) {
        *self = Look::beginning(gesture);
    }

    pub fn walk(&mut self, runs: bool) {
        self.keep(if runs { Gesture::Running } else { Gesture::Walking });
    }

    pub fn stop_walking(&mut self) {
        if matches!(self.gesture, Gesture::Walking | Gesture::Running) {
            self.begin(Gesture::Standing);
        }
    }

    /// A kick in the air goes on until its end.
    pub fn fall(&mut self) {
        if !matches!(self.gesture, Gesture::Kicking | Gesture::KnockedInTheAir) {
            self.keep(Gesture::Falling);
        }
    }

    pub fn land(&mut self) {
        match self.gesture {
            Gesture::Falling => self.begin(Gesture::Landing),
            Gesture::KnockedInTheAir => self.begin(Gesture::KnockedOnTheGround),
            _ => {}
        }
    }

    /// Nothing interrupts a run, nor someone who is knocked.
    pub fn start_again(&mut self) {
        if !matches!(self.gesture, Gesture::Running | Gesture::KnockedInTheAir | Gesture::KnockedOnTheGround)
        {
            self.begin(self.gesture);
        }
    }

    fn keep(&mut self, gesture: Gesture) {
        if self.gesture != gesture {
            self.begin(gesture);
        }
    }

    pub fn animate(&mut self, cycles: f64, is_on_the_ground: bool) {
        self.picture += usize::from(self.plays_on_its_own);
        self.progress += cycles;
        if self.gesture == Gesture::Running && self.progress < 1.0 {
            self.stays[self.picture] = self.stays[self.picture].wrapping_add(1);
        }
        while self.progress >= 1.0 {
            self.progress -= 1.0;
            self.plays_on_its_own = false;
            self.show_the_next_picture(is_on_the_ground);
        }
    }

    fn show_the_next_picture(&mut self, is_on_the_ground: bool) {
        if self.picture + 1 < self.pictures() {
            self.picture += 1;
            return;
        }
        match self.gesture {
            Gesture::Standing | Gesture::Walking | Gesture::Running | Gesture::KnockedInTheAir => {
                self.picture = PICTURE_AFTER_THE_FIRST;
            }
            Gesture::Falling => {
                self.picture = PICTURE_OF_A_LONG_FALL;
                self.plays_on_its_own = true;
            }
            Gesture::Jumping | Gesture::KnockedOnTheGround => {}
            Gesture::Landing | Gesture::Kicking | Gesture::DroppingABomb | Gesture::GettingUp => {
                self.begin(if is_on_the_ground { Gesture::Standing } else { Gesture::Falling });
            }
        }
    }

    fn pictures(&self) -> usize {
        if self.gesture == Gesture::Running { sizes::RUNNING.len() } else { self.sizes().len() }
    }

    fn sizes(&self) -> Sizes {
        match self.gesture {
            Gesture::Standing => sizes::STANDING,
            Gesture::Walking => sizes::WALKING,
            Gesture::Running => sizes::RUNNING[self.picture],
            Gesture::Jumping => sizes::JUMPING,
            Gesture::Falling => sizes::FALLING,
            Gesture::Landing => sizes::LANDING,
            Gesture::Kicking => sizes::KICKING,
            Gesture::DroppingABomb => sizes::DROPPING_A_BOMB,
            Gesture::KnockedInTheAir => sizes::KNOCKED_IN_THE_AIR,
            Gesture::KnockedOnTheGround => sizes::KNOCKED_ON_THE_GROUND,
            Gesture::GettingUp => sizes::GETTING_UP,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CYCLES: f64 = 0.8;
    const ON_THE_GROUND: bool = true;
    const IN_THE_AIR: bool = false;

    fn frames(look: &mut Look, count: usize, is_on_the_ground: bool) {
        for _ in 0..count {
            look.animate(CYCLES, is_on_the_ground);
        }
    }

    fn width(look: &Look) -> f64 {
        look.size().width
    }

    #[test]
    fn igor_stands_again_after_a_kick() {
        let mut look = Look::beginning(Gesture::Kicking);
        frames(&mut look, 12, ON_THE_GROUND);
        assert_eq!(look.gesture, Gesture::Kicking);

        frames(&mut look, 1, ON_THE_GROUND);
        assert_eq!(look.gesture, Gesture::Standing);
    }

    #[test]
    fn a_kick_in_the_air_ends_before_igor_falls() {
        let mut look = Look::beginning(Gesture::Kicking);
        look.fall();
        assert_eq!(look.gesture, Gesture::Kicking);

        frames(&mut look, 13, IN_THE_AIR);
        assert_eq!(look.gesture, Gesture::Falling);
    }

    #[test]
    fn a_long_fall_never_shows_its_beginning_again() {
        let mut look = Look::ENTERING;
        frames(&mut look, 200, IN_THE_AIR);

        assert!(look.picture >= PICTURE_OF_A_LONG_FALL);
    }

    #[test]
    fn a_run_does_not_look_the_same_when_it_stays_on_a_picture() {
        let mut look = Look::beginning(Gesture::Running);
        frames(&mut look, 5, ON_THE_GROUND);
        let first = width(&look);
        look.animate(CYCLES, ON_THE_GROUND);

        assert_eq!(look.picture, 4);
        assert_ne!(width(&look), first);
    }
}
