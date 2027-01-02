use crate::dice::Dice;

const FRAMES_OF_THE_FIRST_FLAME: usize = 8;
const FRAMES_FROM_THE_SECOND_PICTURE_TO_THE_LAST: usize = 6;

/// A flame starts again from its first or its second picture. Nobody touches it, but this choice rolls dice.
#[derive(Clone, Copy, Debug)]
pub struct Torch {
    cycles_before_it_is_hung: f64,
    frames_before_it_starts_again: usize,
}

impl Torch {
    pub fn hung_after(cycles: f64) -> Torch {
        Torch { cycles_before_it_is_hung: cycles, frames_before_it_starts_again: FRAMES_OF_THE_FIRST_FLAME }
    }

    pub fn burn(&mut self, cycles_per_frame: f64, dice: &mut Dice) {
        if self.cycles_before_it_is_hung > 0.0 {
            self.cycles_before_it_is_hung -= cycles_per_frame;
        }
        if self.cycles_before_it_is_hung > 0.0 {
            return;
        }
        self.frames_before_it_starts_again -= 1;
        if self.frames_before_it_starts_again > 0 {
            return;
        }
        let starts_from_the_first_picture = dice.roll(2) == 0;
        self.frames_before_it_starts_again =
            FRAMES_FROM_THE_SECOND_PICTURE_TO_THE_LAST + usize::from(starts_from_the_first_picture);
    }
}
