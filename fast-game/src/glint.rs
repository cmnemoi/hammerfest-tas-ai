use crate::dice::Dice;

const CHANCES: i32 = 100;
const LUCKY_NUMBER: i32 = 1;
const FRAMES_OF_LIGHT: usize = 12;

/// A picture that lights up now and then on a wall. Nobody touches it, but it rolls dice while it is dark.
#[derive(Clone, Copy, Debug)]
pub enum Glint {
    /// The script of the level hangs it at its second frame.
    ToHang,
    Dark,
    Lit {
        frames_left: usize,
    },
    HasJustGoneOut,
}

impl Glint {
    /// Before anything moves: the Flash player reaches the dark picture by itself after the last lit one.
    pub fn burn(&mut self, dice: &mut Dice) {
        match self {
            Glint::Lit { frames_left: 0 } => {
                *self = Glint::HasJustGoneOut;
                self.try_to_light_up(dice);
            }
            Glint::Lit { frames_left } => *frames_left -= 1,
            Glint::ToHang | Glint::Dark | Glint::HasJustGoneOut => {}
        }
    }

    /// Once everything has moved: here a script goes back to the dark picture, and the player obeys last.
    pub fn wait_in_the_dark(&mut self, dice: &mut Dice) {
        match self {
            Glint::ToHang | Glint::HasJustGoneOut => *self = Glint::Dark,
            Glint::Dark => self.try_to_light_up(dice),
            Glint::Lit { .. } => {}
        }
    }

    fn try_to_light_up(&mut self, dice: &mut Dice) {
        if dice.roll(CHANCES) == LUCKY_NUMBER {
            *self = Glint::Lit { frames_left: FRAMES_OF_LIGHT };
        }
    }
}
