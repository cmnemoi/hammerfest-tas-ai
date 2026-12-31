use crate::dice::Dice;

const FRAMES_FROM_THE_SECOND_PICTURE_TO_THE_LAST: usize = 6;

/// A flame starts again from its first or its second picture. Nobody touches it, but this choice rolls dice.
#[derive(Clone, Copy, Debug)]
pub struct Torch {
    frames_before_it_starts_again: usize,
}

impl Torch {
    pub const JUST_HUNG: Torch = Torch { frames_before_it_starts_again: 8 };

    pub fn burn(&mut self, dice: &mut Dice) {
        self.frames_before_it_starts_again -= 1;
        if self.frames_before_it_starts_again > 0 {
            return;
        }
        let starts_from_the_first_picture = dice.roll(2) == 0;
        self.frames_before_it_starts_again =
            FRAMES_FROM_THE_SECOND_PICTURE_TO_THE_LAST + usize::from(starts_from_the_first_picture);
    }
}
