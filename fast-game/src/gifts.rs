//! What the game puts in most levels when Igor takes his time.
//!
//! The letters of CRYSTAL only roll dice when they appear: nobody has to know whether Igor picks them up.

use crate::clock::CYCLES_PER_SECOND;
use crate::geometry::Position;
use crate::portal::WayOut;
use crate::special_object::{ObjectKind, SpecialObject};
use crate::stage::Stage;
use crate::treasure::Treasure;

pub const CYCLES_BEFORE_THE_TREASURE: f64 = 8.0 * CYCLES_PER_SECOND;
const LIFE_OF_THE_TREASURE: f64 = 8.0 * CYCLES_PER_SECOND;
const CYCLES_BETWEEN_LETTERS: f64 = 10.0 * CYCLES_PER_SECOND;
const ROLLS_OF_A_LETTER: usize = 3;

#[derive(Clone, Copy, Debug)]
pub struct Gifts {
    age_of_the_level: f64,
    treasure: Option<Treasure>,
    is_treasure_given: bool,
    letters_given_or_missed: u32,
}

impl Gifts {
    pub fn hiding(treasure: Option<Treasure>) -> Gifts {
        Gifts { age_of_the_level: 0.0, treasure, is_treasure_given: false, letters_given_or_missed: 0 }
    }

    fn update(&mut self, stage: &mut Stage) {
        self.age_of_the_level += stage.clock.cycles_per_frame();
        if self.age_of_the_level >= CYCLES_BEFORE_THE_TREASURE && !self.is_treasure_given {
            self.is_treasure_given = true;
            if let Some(treasure) = self.treasure
                && stage.can_have_objects()
            {
                give(treasure, stage);
            }
        }
        let letters_due = (self.age_of_the_level / CYCLES_BETWEEN_LETTERS) as u32;
        if letters_due > self.letters_given_or_missed {
            self.letters_given_or_missed = letters_due;
            if !stage.is_clear() {
                stage.dice.skip(ROLLS_OF_A_LETTER);
            }
        }
    }

    pub fn place_of_the_umbrella(&self, stage: &Stage) -> Option<Position> {
        let umbrella = self.treasure.filter(|&treasure| levels_skipped_by(treasure, stage).is_some())?;
        Some(umbrella.position_in(stage.level))
    }
}

pub fn update(stage: &mut Stage) {
    if let Some(mut gifts) = stage.gifts {
        gifts.update(stage);
        stage.gifts = Some(gifts);
    }
}

fn give(treasure: Treasure, stage: &mut Stage) {
    let kind = match levels_skipped_by(treasure, stage) {
        Some(levels) => ObjectKind::umbrella(treasure.number, levels),
        None if stage.options.objects_have_effects => ObjectKind::with_an_unknown_effect(treasure.number),
        None => ObjectKind::without_effect(treasure.number),
    };
    SpecialObject::put(kind, treasure.position_in(stage.level), LIFE_OF_THE_TREASURE, stage);
}

/// If it is an umbrella, and Igor wants to leave with it.
fn levels_skipped_by(treasure: Treasure, stage: &Stage) -> Option<u32> {
    let is_wanted = stage.options.objects_have_effects && stage.way_out == WayOut::Umbrella;
    treasure.levels_skipped().filter(|_| is_wanted)
}
