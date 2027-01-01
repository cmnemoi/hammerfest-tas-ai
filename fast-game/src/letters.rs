//! The letters of CRISTAL. Igor gains a life when he has them all, and the enemies of the level disappear.

use std::fmt;
use std::str::FromStr;

use crate::dice::Dice;
use crate::geometry::{COLUMNS, Cell, Position, ROWS};
use crate::level::Level;

const WORD: [char; 7] = ['C', 'R', 'I', 'S', 'T', 'A', 'L'];
/// How likely each letter is.
const WEIGHTS: [i32; WORD.len()] = [10, 10, 6, 5, 5, 10, 4];
const TOTAL_WEIGHT: i32 = 50;

/// By its place in the word.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Letter(usize);

/// The different letters that Igor has.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Letters {
    are_there: [bool; WORD.len()],
}

impl Letters {
    pub fn add(&mut self, letter: Letter) {
        self.are_there[letter.0] = true;
    }

    pub fn has(self, letter: Letter) -> bool {
        self.are_there[letter.0]
    }

    pub fn count(self) -> usize {
        self.are_there.iter().filter(|&&is_there| is_there).count()
    }

    pub fn are_complete(self) -> bool {
        self.count() == WORD.len()
    }

    pub fn only_lack_one(self) -> bool {
        self.count() + 1 == WORD.len()
    }
}

/// As in `CIL`.
impl fmt::Display for Letters {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        WORD.iter()
            .zip(self.are_there)
            .filter(|&(_, is_there)| is_there)
            .try_for_each(|(name, _)| write!(formatter, "{name}"))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotALetter;

impl FromStr for Letters {
    type Err = NotALetter;

    fn from_str(names: &str) -> Result<Letters, NotALetter> {
        let mut letters = Letters::default();
        for name in names.chars() {
            let place = WORD.iter().position(|&letter| letter == name).ok_or(NotALetter)?;
            letters.add(Letter(place));
        }
        Ok(letters)
    }
}

/// The letters that a level may give, in the order of their draw.
#[derive(Clone, Copy, Debug)]
pub struct Bag {
    letters: [Letter; WORD.len()],
    count: usize,
}

impl Bag {
    /// Draws different letters. A letter drawn twice is drawn again, which rolls more dice.
    pub fn draw(count: usize, dice: &mut Dice) -> Bag {
        let mut bag = Bag { letters: [Letter(0); WORD.len()], count: 0 };
        while bag.count < count.min(WORD.len()) {
            let letter = letter_at(dice.roll(TOTAL_WEIGHT));
            if !bag.letters().contains(&letter) {
                bag.letters[bag.count] = letter;
                bag.count += 1;
            }
        }
        bag
    }

    pub fn letters(&self) -> &[Letter] {
        &self.letters[..self.count]
    }

    /// Which letter the level gives now, and where.
    pub fn pick(&self, level: &Level, dice: &mut Dice) -> Option<(Letter, Position)> {
        let row = dice.roll(ROWS as i32);
        let column = dice.roll(COLUMNS as i32);
        let place = dice.roll(self.count as i32) as usize;
        let letter = *self.letters().get(place)?;
        Some((letter, above_the_ground(Cell { column, row }, level).standing_position()))
    }
}

fn letter_at(place: i32) -> Letter {
    let mut end = 0;
    let is_reached = |weight: &i32| {
        end += weight;
        place < end
    };
    Letter(WEIGHTS.iter().position(is_reached).unwrap_or_default())
}

/// The first ground below, and then from the top of the level. A wall is no ground.
fn above_the_ground(cell: Cell, level: &Level) -> Cell {
    let below = cell.row..ROWS as i32;
    let from_the_top = 1..=cell.row;
    below
        .chain(from_the_top)
        .map(|row| Cell { row, ..cell })
        .find(|ground| ground.row > 0 && level.is_ground(*ground))
        .map_or(cell, Cell::above)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_are_told_in_the_order_of_the_word() {
        assert_eq!("LCI".parse::<Letters>().unwrap().to_string(), "CIL");
    }

    #[test]
    fn a_word_with_another_letter_is_refused() {
        assert_eq!("CRX".parse::<Letters>(), Err(NotALetter));
    }

    #[test]
    fn the_same_letter_twice_counts_once() {
        assert_eq!("CC".parse::<Letters>().unwrap().count(), 1);
    }

    #[test]
    fn a_bag_has_as_many_different_letters_as_wanted() {
        let bag = Bag::draw(4, &mut Dice::with_state(42));

        let mut letters = Letters::default();
        bag.letters().iter().for_each(|&letter| letters.add(letter));
        assert_eq!(letters.count(), 4);
    }
}
