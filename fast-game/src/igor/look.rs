//! Shots touch the picture of Igor, so its size at each step of his animations matters.

use super::sizes::{Pictures, Sizes};
use crate::geometry::Size;

const PICTURES_OF_A_RUN: usize = 6;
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
    pictures: &'static Pictures,
    gesture: Gesture,
    picture: usize,
    /// How far the current picture is from the next one.
    progress: f64,
    /// A long fall plays on its own, one picture per frame, until its next step.
    plays_on_its_own: bool,
    /// How many times each picture of the run stayed for one more frame.
    stays: [u8; PICTURES_OF_A_RUN],
}

impl Look {
    pub fn entering(pictures: &'static Pictures) -> Look {
        Look::beginning(Gesture::Falling, pictures)
    }

    fn beginning(gesture: Gesture, pictures: &'static Pictures) -> Look {
        Look {
            pictures,
            gesture,
            picture: 0,
            progress: 0.0,
            plays_on_its_own: false,
            stays: [0; PICTURES_OF_A_RUN],
        }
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
        *self = Look::beginning(gesture, self.pictures);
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
        if self.picture + 1 < self.count_pictures() {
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

    fn count_pictures(&self) -> usize {
        if self.gesture == Gesture::Running { PICTURES_OF_A_RUN } else { self.sizes().len() }
    }

    fn sizes(&self) -> Sizes {
        match self.gesture {
            Gesture::Standing => self.pictures.standing,
            Gesture::Walking => self.pictures.walking,
            Gesture::Running => self.pictures.running[self.picture],
            Gesture::Jumping => self.pictures.jumping,
            Gesture::Falling => self.pictures.falling,
            Gesture::Landing => self.pictures.landing,
            Gesture::Kicking => self.pictures.kicking,
            Gesture::DroppingABomb => self.pictures.dropping_a_bomb,
            Gesture::KnockedInTheAir => self.pictures.knocked_in_the_air,
            Gesture::KnockedOnTheGround => self.pictures.knocked_on_the_ground,
            Gesture::GettingUp => self.pictures.getting_up,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::sizes::WITH_HEAD_1;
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
        let mut look = Look::beginning(Gesture::Kicking, &WITH_HEAD_1);
        frames(&mut look, 12, ON_THE_GROUND);
        assert_eq!(look.gesture, Gesture::Kicking);

        frames(&mut look, 1, ON_THE_GROUND);
        assert_eq!(look.gesture, Gesture::Standing);
    }

    #[test]
    fn a_kick_in_the_air_ends_before_igor_falls() {
        let mut look = Look::beginning(Gesture::Kicking, &WITH_HEAD_1);
        look.fall();
        assert_eq!(look.gesture, Gesture::Kicking);

        frames(&mut look, 13, IN_THE_AIR);
        assert_eq!(look.gesture, Gesture::Falling);
    }

    #[test]
    fn a_long_fall_never_shows_its_beginning_again() {
        let mut look = Look::entering(&WITH_HEAD_1);
        frames(&mut look, 200, IN_THE_AIR);

        assert!(look.picture >= PICTURE_OF_A_LONG_FALL);
    }

    #[test]
    fn a_run_does_not_look_the_same_when_it_stays_on_a_picture() {
        let mut look = Look::beginning(Gesture::Running, &WITH_HEAD_1);
        frames(&mut look, 5, ON_THE_GROUND);
        let first = width(&look);
        look.animate(CYCLES, ON_THE_GROUND);

        assert_eq!(look.picture, 4);
        assert_ne!(width(&look), first);
    }
}
