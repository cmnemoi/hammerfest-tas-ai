//! What the game puts in most levels when Igor takes his time.
//!
//! The letters of CRYSTAL and the objects that give points only roll dice when they appear: nobody has to
//! know whether Igor picks them up.

use crate::clock::CYCLES_PER_SECOND;
use crate::dice::Dice;
use crate::geometry::Position;
use crate::special_object::{ObjectKind, SpecialObject};
use crate::stage::Stage;

const CYCLES_BEFORE_THE_TREASURE: f64 = 8.0 * CYCLES_PER_SECOND;
const LIFE_OF_THE_TREASURE: f64 = 8.0 * CYCLES_PER_SECOND;
const ROLLS_FOR_THE_TREASURE: usize = 2;
const CYCLES_BETWEEN_LETTERS: f64 = 10.0 * CYCLES_PER_SECOND;
const ROLLS_OF_A_LETTER: usize = 3;

#[derive(Clone, Copy, Debug)]
pub struct Gifts {
    age_of_the_level: f64,
    treasure: Option<Treasure>,
    letters_given: u32,
}

/// The special object that the level will give.
#[derive(Clone, Copy, Debug)]
struct Treasure {
    kind: ObjectKind,
    place: Position,
}

impl Gifts {
    /// Nothing when the level has no place for them.
    pub fn drawn_by(dice: &mut Dice, rolls: usize, places: &[Position]) -> Option<Gifts> {
        let place = dice.roll(i32::try_from(places.len()).ok()?);
        let place = *places.get(usize::try_from(place).ok()?)?;
        let treasure = Treasure { kind: ObjectKind::drawn_by(dice), place };
        dice.skip(rolls - ROLLS_FOR_THE_TREASURE);
        Some(Gifts { age_of_the_level: 0.0, treasure: Some(treasure), letters_given: 0 })
    }

    fn update(&mut self, stage: &mut Stage) {
        self.age_of_the_level += stage.clock.cycles_per_frame();
        if self.age_of_the_level >= CYCLES_BEFORE_THE_TREASURE
            && let Some(Treasure { kind, place }) = self.treasure.take()
            && stage.can_have_objects()
        {
            SpecialObject::put(kind, place, LIFE_OF_THE_TREASURE, stage);
        }
        let letters_due = (self.age_of_the_level / CYCLES_BETWEEN_LETTERS) as u32;
        if letters_due > self.letters_given && stage.can_have_objects() {
            self.letters_given = letters_due;
            stage.dice.skip(ROLLS_OF_A_LETTER);
        }
    }
}

pub fn update(stage: &mut Stage) {
    if let Some(mut gifts) = stage.gifts {
        gifts.update(stage);
        stage.gifts = Some(gifts);
    }
}
