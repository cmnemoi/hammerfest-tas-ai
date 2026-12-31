//! What the game puts in most levels when Igor takes his time.
//!
//! Nobody needs these objects, but they roll dice.

use crate::clock::CYCLES_PER_SECOND;
use crate::dice::Dice;
use crate::geometry::Position;
use crate::stage::{Birth, Stage};

const CYCLES_BEFORE_THE_TREASURE: f64 = 8.0 * CYCLES_PER_SECOND;
const LIFE_OF_THE_TREASURE: f64 = 8.0 * CYCLES_PER_SECOND;
const ROLLS_OF_A_STAR: usize = 4;
/// Close enough to pick the treasure up, or almost.
const REACH_OF_THE_TREASURE: f64 = 50.0;
const CYCLES_BETWEEN_LETTERS: f64 = 10.0 * CYCLES_PER_SECOND;
const ROLLS_OF_A_LETTER: usize = 3;

#[derive(Clone, Copy, Debug)]
pub struct Gifts {
    age_of_the_level: f64,
    treasure: Option<Treasure>,
    letters_given: u32,
}

/// A special object, with stars around it.
#[derive(Clone, Copy, Debug)]
struct Treasure {
    birth: Birth,
    life_left: f64,
}

impl Gifts {
    pub const TO_COME: Gifts = Gifts { age_of_the_level: 0.0, treasure: None, letters_given: 0 };

    pub fn birth_of_the_treasure(&self) -> Option<Birth> {
        self.treasure.filter(|treasure| treasure.life_left > 0.0).map(|treasure| treasure.birth)
    }

    pub fn sparkle(dice: &mut Dice) {
        if dice.roll(4) == 0 {
            dice.skip(ROLLS_OF_A_STAR);
        }
    }

    fn update(&mut self, stage: &mut Stage) {
        let cycles = stage.clock.cycles_per_frame();
        self.age_of_the_level += cycles;
        if let Some(treasure) = &mut self.treasure {
            treasure.life_left -= cycles;
        } else if self.age_of_the_level >= CYCLES_BEFORE_THE_TREASURE {
            self.treasure = Some(Treasure { birth: stage.next_birth(), life_left: LIFE_OF_THE_TREASURE });
        }
        let letters_due = (self.age_of_the_level / CYCLES_BETWEEN_LETTERS) as u32;
        if letters_due > self.letters_given && stage.can_have_objects() {
            self.letters_given = letters_due;
            stage.dice.skip(ROLLS_OF_A_LETTER);
        }
        let is_near = |place: &Position| place.distance_to(stage.igor.body.position) <= REACH_OF_THE_TREASURE;
        stage.breaks_an_unknown_rule |= self.birth_of_the_treasure().is_some()
            && stage.level.places_for_the_treasure().iter().any(is_near);
    }
}

pub fn update(stage: &mut Stage) {
    if let Some(mut gifts) = stage.gifts {
        gifts.update(stage);
        stage.gifts = Some(gifts);
    }
}
