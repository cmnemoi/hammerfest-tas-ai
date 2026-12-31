//! Looks for routes that leave the next level with the umbrella that Igor wants there.
//!
//! The dice that Igor leaves behind choose the object of the next level. A route that differs a little
//! from a quick one takes about as long, but leaves other dice.

use super::polish::{change, follow_to_the_end};
use super::umbrella::Wish;
use super::{FIRST_DICE, LARGEST_DICE, Route, in_parallel, keep_the_quickest};
use crate::dice::Dice;
use crate::entrance::Entrance;
use crate::game::Game;
use crate::level::Level;

/// From this route, the changes lead to other dice at each step.
const CHANGES_FROM_THE_SAME_ROUTE: usize = 50;

#[derive(Clone, Copy, Debug)]
pub struct LuckEffort {
    pub changes_tried: usize,
    /// How long luck may cost.
    pub most_frames_lost: usize,
    pub routes_wanted: usize,
    /// Another seed finds other routes.
    pub seed: u32,
}

/// The quickest routes that make the wish come true, from routes that may not.
pub fn make_a_wish_come_true(
    routes: &[Route],
    level: &Level,
    entrance: Entrance,
    wish: &Wish,
    effort: LuckEffort,
) -> Vec<Route> {
    let start = Game::start(level, entrance);
    let mut dice = Dice::with_state(FIRST_DICE + effort.seed);
    let starts: Vec<(&Route, Dice)> =
        routes.iter().map(|route| (route, Dice::with_state(dice.roll(LARGEST_DICE) as u32))).collect();
    let mut lucky_ones =
        in_parallel(&starts, |&(route, dice)| change_its_luck(route, &start, wish, effort, dice));
    keep_the_quickest(&mut lucky_ones, effort.routes_wanted);
    lucky_ones
}

fn change_its_luck(
    route: &Route,
    start: &Game,
    wish: &Wish,
    effort: LuckEffort,
    mut dice: Dice,
) -> Vec<Route> {
    let longest = route.frames() + effort.most_frames_lost;
    let mut lucky_ones = Vec::new();
    let mut current = route.clone();
    for tried in 0..effort.changes_tried {
        if tried % CHANGES_FROM_THE_SAME_ROUTE == 0 {
            current.clone_from(route);
        }
        let changed = change(&current.keys, &mut dice);
        let end = follow_to_the_end(&changed, start).filter(|(route, _)| route.frames() <= longest);
        if let Some((route, game)) = end {
            if wish.comes_true(&game) {
                lucky_ones.push(route.clone());
            }
            current = route;
        }
    }
    keep_the_quickest(&mut lucky_ones, effort.routes_wanted);
    lucky_ones
}
