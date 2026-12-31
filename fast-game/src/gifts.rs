//! What the game puts in most levels when Igor takes his time.
//!
//! Among all these objects, only umbrellas are useful: they skip levels. The other ones only roll dice.

use crate::clock::CYCLES_PER_SECOND;
use crate::dice::Dice;
use crate::geometry::{Position, Size};
use crate::igor::Igor;
use crate::portal::WayOut;
use crate::stage::{Birth, Stage};
use crate::treasure::Treasure;

pub const CYCLES_BEFORE_THE_TREASURE: f64 = 8.0 * CYCLES_PER_SECOND;
const LIFE_OF_THE_TREASURE: f64 = 8.0 * CYCLES_PER_SECOND;
const ROLLS_OF_A_STAR: usize = 4;
/// Close enough to pick the treasure up, or almost.
const REACH_OF_THE_TREASURE: f64 = 50.0;
const SIZE_OF_AN_UMBRELLA: Size = Size { width: 37.65, height: 33.25 };
const CYCLES_BETWEEN_LETTERS: f64 = 10.0 * CYCLES_PER_SECOND;
const ROLLS_OF_A_LETTER: usize = 3;

#[derive(Clone, Copy, Debug)]
pub struct Gifts {
    age_of_the_level: f64,
    hidden: Option<Treasure>,
    shown: Option<Shown>,
    letters_given: u32,
    levels_skipped: Option<u32>,
}

/// The treasure once it is in the level, with stars around it.
#[derive(Clone, Copy, Debug)]
struct Shown {
    birth: Birth,
    life_left: f64,
}

impl Gifts {
    pub fn hiding(treasure: Option<Treasure>) -> Gifts {
        Gifts { age_of_the_level: 0.0, hidden: treasure, shown: None, letters_given: 0, levels_skipped: None }
    }

    pub fn birth_of_the_treasure(&self) -> Option<Birth> {
        self.shown.filter(|treasure| treasure.life_left > 0.0).map(|treasure| treasure.birth)
    }

    /// Once Igor has taken an umbrella.
    pub fn levels_skipped(&self) -> Option<u32> {
        self.levels_skipped
    }

    pub fn sparkle(dice: &mut Dice) {
        if dice.roll(4) == 0 {
            dice.skip(ROLLS_OF_A_STAR);
        }
    }

    fn update(&mut self, stage: &mut Stage) {
        let cycles = stage.clock.cycles_per_frame();
        self.age_of_the_level += cycles;
        if let Some(treasure) = &mut self.shown {
            treasure.life_left -= cycles;
        } else if self.age_of_the_level >= CYCLES_BEFORE_THE_TREASURE && stage.can_have_objects() {
            self.shown = Some(Shown { birth: stage.next_birth(), life_left: LIFE_OF_THE_TREASURE });
        }
        let letters_due = (self.age_of_the_level / CYCLES_BETWEEN_LETTERS) as u32;
        if letters_due > self.letters_given && stage.can_have_objects() {
            self.letters_given = letters_due;
            stage.dice.skip(ROLLS_OF_A_LETTER);
        }
        let is_near = |place: &Position| place.is_within(REACH_OF_THE_TREASURE, stage.igor.body.position);
        stage.breaks_an_unknown_rule |= self.birth_of_the_treasure().is_some()
            && self.umbrella(stage).is_none()
            && stage.level.places_for_the_treasure().iter().any(is_near);
    }

    pub fn place_of_the_umbrella(&self, stage: &Stage) -> Option<Position> {
        self.umbrella(stage).map(|(place, _)| place)
    }

    /// Where it is, and how many levels it skips, if Igor wants to leave with it.
    fn umbrella(&self, stage: &Stage) -> Option<(Position, u32)> {
        let is_wanted = stage.options.objects_have_effects && stage.way_out == WayOut::Umbrella;
        let treasure = self.hidden.filter(|_| is_wanted)?;
        Some((stage.level.places_for_the_treasure()[treasure.place], treasure.levels_skipped()?))
    }
}

pub fn update(stage: &mut Stage) {
    if let Some(mut gifts) = stage.gifts {
        gifts.update(stage);
        stage.gifts = Some(gifts);
    }
}

pub fn meet_igor(igor: &Igor, stage: &mut Stage) {
    let Some(mut gifts) = stage.gifts else { return };
    let Some((place, levels)) = gifts.umbrella(stage) else { return };
    let own_cell = place.cell();
    let is_within_reach = [own_cell, own_cell.left(), own_cell.right(), own_cell.above(), own_cell.below()]
        .contains(&igor.body.position.cell())
        && igor.overlaps(place, SIZE_OF_AN_UMBRELLA);
    if gifts.birth_of_the_treasure().is_some() && is_within_reach {
        gifts.levels_skipped = Some(levels);
        stage.gifts = Some(gifts);
    }
}
