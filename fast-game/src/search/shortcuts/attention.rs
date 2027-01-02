//! Shares the searches between the levels.
//!
//! Most levels never give a shortcut, and a level that has just given one often gives another. So each level is
//! searched a little, then those that promise the most are searched again and again.

use std::iter;

/// Of a level that shows nothing.
const USUAL_PROMISE: f64 = 1.0;
/// Of an exit that only misses the luck of a few rolls. It falls with the distance.
const PROMISE_OF_A_CLOSE_EXIT: f64 = 10.0;
const PROMISE_OF_A_SHORTCUT: f64 = 40.0;
/// The next rounds know more, so no level takes a whole one when there are others.
const LARGEST_SHARE_OF_A_ROUND: usize = 4;

pub struct Attention {
    levels: Vec<WatchedLevel>,
}

struct WatchedLevel {
    /// Its number in the run, from 0.
    place: usize,
    searches_since_its_last_shortcut: usize,
    gave_a_shortcut: bool,
    /// Between its quicker exits and the recorded one.
    smallest_distance: f64,
}

impl Attention {
    pub fn between(places: impl IntoIterator<Item = usize>) -> Attention {
        let watched = |place| WatchedLevel {
            place,
            searches_since_its_last_shortcut: 0,
            gave_a_shortcut: false,
            smallest_distance: f64::INFINITY,
        };
        Attention { levels: places.into_iter().map(watched).collect() }
    }

    /// The level of each search of the next round.
    pub fn choose(&mut self, searches: usize) -> Vec<usize> {
        let Some(even_share) = searches.checked_div(self.levels.len()) else { return Vec::new() };
        let most_in_a_level = (even_share + 1).max(searches / LARGEST_SHARE_OF_A_ROUND);
        let mut searches_of_the_round = vec![0; self.levels.len()];
        let mut chosen = Vec::with_capacity(searches);
        while chosen.len() < searches {
            let Some((level, searches_of_this_one)) = iter::zip(&mut self.levels, &mut searches_of_the_round)
                .filter(|(_, searches)| **searches < most_in_a_level)
                .min_by(|(one, _), (other, _)| {
                    one.effort_for_its_promise().total_cmp(&other.effort_for_its_promise())
                })
            else {
                break;
            };
            level.searches_since_its_last_shortcut += 1;
            *searches_of_this_one += 1;
            chosen.push(level.place);
        }
        chosen
    }

    /// A search has found a quicker exit, at this distance of the recorded one.
    pub fn came_within(&mut self, place: usize, distance: f64) {
        if let Some(level) = self.level(place) {
            level.smallest_distance = level.smallest_distance.min(distance);
        }
    }

    pub fn gave_a_shortcut(&mut self, place: usize) {
        if let Some(level) = self.level(place) {
            level.gave_a_shortcut = true;
            level.searches_since_its_last_shortcut = 0;
        }
    }

    fn level(&mut self, place: usize) -> Option<&mut WatchedLevel> {
        self.levels.iter_mut().find(|level| level.place == place)
    }
}

impl WatchedLevel {
    /// The next search goes where it is the smallest.
    fn effort_for_its_promise(&self) -> f64 {
        let of_its_exits = PROMISE_OF_A_CLOSE_EXIT / (1.0 + self.smallest_distance);
        let of_its_shortcuts = if self.gave_a_shortcut { PROMISE_OF_A_SHORTCUT } else { 0.0 };
        self.searches_since_its_last_shortcut as f64 / (USUAL_PROMISE + of_its_exits + of_its_shortcuts)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FAR: f64 = 400.0;
    const NEAR: f64 = 0.5;

    #[test]
    fn each_level_is_searched_once_before_any_other_is_searched_again() {
        let mut attention = Attention::between([3, 5, 8]);
        attention.came_within(3, NEAR);

        assert_eq!(sorted(attention.choose(3)), [3, 5, 8]);
    }

    #[test]
    fn a_level_whose_exits_come_close_to_the_recorded_one_is_searched_more_often() {
        let mut attention = Attention::between(0..5);
        attention.came_within(1, NEAR);
        attention.came_within(2, FAR);

        let chosen = attention.choose(20);

        assert!(count(&chosen, 1) > count(&chosen, 2));
        assert!(count(&chosen, 0) > 0);
    }

    #[test]
    fn the_closest_exit_of_a_level_is_remembered() {
        let mut attention = Attention::between(0..5);
        attention.came_within(0, NEAR);
        attention.came_within(0, FAR);

        let chosen = attention.choose(20);

        assert!(count(&chosen, 0) > count(&chosen, 1));
    }

    #[test]
    fn a_level_that_gives_a_shortcut_is_searched_again_at_once() {
        let mut attention = Attention::between(0..10);
        attention.choose(10);
        attention.gave_a_shortcut(7);

        assert!(count(&attention.choose(16), 7) > 1);
    }

    #[test]
    fn a_level_does_not_take_all_the_searches_of_a_round() {
        let mut attention = Attention::between(0..10);
        attention.choose(100);
        attention.came_within(7, 0.0);
        attention.gave_a_shortcut(7);

        assert!(count(&attention.choose(64), 7) < 32);
    }

    #[test]
    fn a_level_alone_takes_all_the_searches() {
        assert_eq!(Attention::between([4]).choose(40), [4; 40]);
    }

    #[test]
    fn without_any_level_there_is_nothing_to_search() {
        assert_eq!(Attention::between([]).choose(5), [] as [usize; 0]);
    }

    fn sorted(mut places: Vec<usize>) -> Vec<usize> {
        places.sort_unstable();
        places
    }

    fn count(chosen: &[usize], place: usize) -> usize {
        chosen.iter().filter(|&&other| other == place).count()
    }
}
