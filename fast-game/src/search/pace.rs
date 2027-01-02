//! How many games an exploration keeps, and how long it holds its keys. No single size is the best one: many
//! small explorations of different sizes find more than a few large ones.

use super::LARGEST_DICE;
use crate::dice::Dice;

const MOST_GAMES_KEPT: usize = 64;
const FEWEST_GAMES_KEPT: usize = 2;
/// Longer holds than in a fight: the routes are as good, and the explorations are quicker.
const SHORTEST_HOLD: i32 = 6;
const LONGEST_HOLD: i32 = 16;

/// Keeping twice as many games takes twice the time, so it happens half as often: each size gets about as much
/// time as the others.
pub fn games_kept(dice: &mut Dice) -> usize {
    let sizes_weighted = (MOST_GAMES_KEPT / FEWEST_GAMES_KEPT * 2) as i32;
    let drawn = 1 + dice.roll(sizes_weighted - 1);
    MOST_GAMES_KEPT >> drawn.ilog2()
}

pub fn frames_between_choices(dice: &mut Dice) -> usize {
    (SHORTEST_HOLD + dice.roll(LONGEST_HOLD - SHORTEST_HOLD + 1)) as usize
}

pub fn other_dice(dice: &mut Dice) -> Dice {
    Dice::with_state(dice.roll(LARGEST_DICE) as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_size_of_exploration_keeps_about_as_many_games_as_the_others_in_all() {
        let mut dice = Dice::with_state(1);
        let sizes: Vec<usize> = (0..6400).map(|_| games_kept(&mut dice)).collect();

        for size in [2, 4, 8, 16, 32, 64] {
            let games: usize = sizes.iter().filter(|&&other| other == size).sum();
            assert!((3200..12_800).contains(&games), "{games} games in the explorations of {size}");
        }
    }
}
