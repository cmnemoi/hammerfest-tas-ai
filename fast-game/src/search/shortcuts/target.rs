//! How far an exit is from the recorded one. The dice follow each other in a fixed order, so the number of
//! rolls between two of their states is a distance: a search can come closer to the good one step by step.

use std::collections::HashMap;

use super::recorded_run::RecordedRun;
use crate::dice::Dice;
use crate::entrance::Entrance;
use crate::inheritance::Inheritance;
use crate::level::Level;

/// No level rolls them so many times.
const MOST_ROLLS: usize = 60_000;
const ROLLS_TOO_FAR: f64 = 400.0;
const PIXELS_TOO_FAR: f64 = 100.0;
const COST_OF_A_PIXEL: f64 = 0.3;
const COST_OF_A_CYCLE_OF_SHAKING: f64 = 2.5;

pub struct Target<'level> {
    usual: Inheritance,
    /// Nothing if the fast game does not know the next level: its dice must then be exactly the same.
    next: Option<(Entrance, &'level Level)>,
    rolls_before: HashMap<u32, usize>,
}

impl<'level> Target<'level> {
    /// Nothing after the last level, which is left in any way.
    pub fn after(place: usize, run: &RecordedRun<'level>) -> Option<Target<'level>> {
        let left = run.levels[place].as_ref()?;
        let next = run.levels.get(place + 1)?;
        let mut dice = Dice::with_state(left.entrance().dice);
        let mut rolls_before = HashMap::with_capacity(MOST_ROLLS);
        for rolls in 0..MOST_ROLLS {
            rolls_before.entry(dice.state()).or_insert(rolls);
            dice.skip(1);
        }
        let next = next.as_ref().map(|next| (next.entrance(), next.level()));
        Some(Target { usual: left.inheritance, next, rolls_before })
    }

    pub fn has_the_dice_of(&self, inheritance: Inheritance) -> bool {
        self.dice_after_the_letters(inheritance) == self.dice_after_the_letters(self.usual)
    }

    pub fn distance_to(&self, inheritance: Inheritance) -> f64 {
        let rolls = |inheritance| self.rolls_before.get(&self.dice_after_the_letters(inheritance));
        let rolls_away = match (rolls(inheritance), rolls(self.usual)) {
            (Some(&one), Some(&other)) => one.abs_diff(other) as f64,
            _ => ROLLS_TOO_FAR,
        };
        let keeps_his_column =
            self.next.is_none_or(|(entrance, _)| self.usual.keeps_igor_in_his_column(&entrance));
        let pixels_away = if keeps_his_column { (inheritance.x - self.usual.x).abs() } else { 0.0 };
        let shaking_away = (inheritance.shaking.left - self.usual.shaking.left).abs();
        rolls_away.min(ROLLS_TOO_FAR)
            + pixels_away.min(PIXELS_TOO_FAR) * COST_OF_A_PIXEL
            + shaking_away * COST_OF_A_CYCLE_OF_SHAKING
    }

    fn dice_after_the_letters(&self, inheritance: Inheritance) -> u32 {
        self.next.map_or(inheritance.dice, |(entrance, level)| {
            inheritance.entrance_instead_of(self.usual, entrance, level).dice_after_the_letters()
        })
    }
}
