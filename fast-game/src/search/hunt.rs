//! How long it takes to hurt Tuberculoz with blocks of ice as often as needed.

/// It stays out of reach that long after each wound.
const FRAMES_BETWEEN_TWO_WOUNDS: f64 = 120.0;
/// It throws new bombs, and waits for their oranges to die before it throws others.
const FRAMES_PER_NEW_ORANGE: f64 = 100.0;
/// It throws its bombs, they explode, then Igor freezes the oranges and pushes them.
const FRAMES_BEFORE_THE_NEXT_ORANGE: f64 = 260.0;
/// An orange is worth preparing even when it could not hurt the boss yet.
const WORTH_OF_THE_PREPARATIONS: f64 = 0.2;

/// Longer than the preparation of any orange: having one more is always progress.
const NO_ORANGE_YET: f64 = 600.0;

#[derive(Clone, Copy, Debug)]
pub struct Hunt {
    pub wounds_left: usize,
    pub frames_out_of_reach: f64,
}

impl Hunt {
    /// Knowing in how many frames each orange could slide into the boss.
    pub fn frames_left(self, mut oranges: Vec<f64>) -> f64 {
        oranges.sort_by(f64::total_cmp);
        oranges.truncate(self.wounds_left);
        let mut last_orange = 0.0;
        let mut last_wound = self.frames_out_of_reach - FRAMES_BETWEEN_TWO_WOUNDS;
        for wound in 0..self.wounds_left {
            last_orange = oranges
                .get(wound)
                .copied()
                .unwrap_or_else(|| (last_orange + FRAMES_PER_NEW_ORANGE).max(FRAMES_BEFORE_THE_NEXT_ORANGE));
            last_wound = last_orange.max(last_wound + FRAMES_BETWEEN_TWO_WOUNDS);
        }
        let missing_oranges = self.wounds_left - oranges.len();
        let preparations = oranges.iter().sum::<f64>() + missing_oranges as f64 * NO_ORANGE_YET;
        let next_wound = oranges.first().map_or(0.0, |orange| orange.max(self.frames_out_of_reach));
        last_wound + (preparations + next_wound) * WORTH_OF_THE_PREPARATIONS
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HUNT: Hunt = Hunt { wounds_left: 3, frames_out_of_reach: 0.0 };

    #[test]
    fn a_wound_is_progress() {
        let wounded = Hunt { wounds_left: 2, frames_out_of_reach: FRAMES_BETWEEN_TWO_WOUNDS };

        assert!(wounded.frames_left(vec![]) < HUNT.frames_left(vec![1.0]));
    }

    #[test]
    fn a_blast_that_only_puts_the_boss_out_of_reach_is_a_waste() {
        let protected = Hunt { frames_out_of_reach: FRAMES_BETWEEN_TWO_WOUNDS, ..HUNT };

        assert!(protected.frames_left(vec![20.0]) > HUNT.frames_left(vec![20.0]));
    }

    #[test]
    fn an_orange_closer_to_the_boss_is_progress_even_when_it_is_out_of_reach() {
        let protected = Hunt { frames_out_of_reach: 100.0, ..HUNT };

        assert!(protected.frames_left(vec![20.0]) < protected.frames_left(vec![40.0]));
        assert!(protected.frames_left(vec![40.0]) < protected.frames_left(vec![]));
    }

    #[test]
    fn oranges_that_are_not_needed_do_not_count() {
        let last_wound = Hunt { wounds_left: 1, ..HUNT };

        assert!(last_wound.frames_left(vec![20.0, 300.0]) <= last_wound.frames_left(vec![20.0]));
    }
}
