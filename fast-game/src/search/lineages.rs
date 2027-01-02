//! Several routes, each from its own beginning.
//!
//! A search that only improves its best route soon keeps to its first idea. Here each route gets better
//! on its own, and the quickest ones get most of the work.

use super::{Route, keep_the_quickest};
use crate::dice::Dice;

const MOST_LINEAGES: usize = 50;
/// Out of 100, each time a lineage could be chosen: 63 go to the quickest one, 23 to the next one...
const CHANCE_TO_LOOK_FURTHER: i32 = 37;

/// Where a lineage is until the next time something is learnt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Place(usize);

/// Only the last route of each one, from the quickest.
#[derive(Clone, Debug, Default)]
pub struct Lineages {
    routes: Vec<Route>,
}

impl Lineages {
    pub fn is_empty(&self) -> bool {
        self.routes.is_empty()
    }

    pub fn quickest(&self) -> Option<&Route> {
        self.routes.first()
    }

    pub fn choose(&self, dice: &mut Dice) -> Option<(Place, &Route)> {
        let last = self.routes.len().checked_sub(1)?;
        let mut place = 0;
        while dice.roll(100) < CHANCE_TO_LOOK_FURTHER {
            place += 1;
        }
        let place = place.min(last);
        Some((Place(place), &self.routes[place]))
    }

    /// A route that comes from nowhere starts its own lineage. Another one takes the place of the route
    /// it comes from, unless it is worse: one that is as good may open the way to a better one.
    pub fn learn(&mut self, routes: impl IntoIterator<Item = (Option<Place>, Route)>) {
        let mut newcomers = Vec::new();
        for (origin, route) in routes {
            match origin {
                None => newcomers.push(route),
                Some(Place(place)) if route.rank() <= self.routes[place].rank() => self.routes[place] = route,
                Some(_) => {}
            }
        }
        self.routes.extend(newcomers);
        keep_the_quickest(&mut self.routes, MOST_LINEAGES);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keys::Keys;

    fn route(frames: usize) -> Route {
        Route { keys: vec![Keys::default(); frames], bombs_for_nothing: 0 }
    }

    fn lineages(all_frames: &[usize]) -> Lineages {
        let mut lineages = Lineages::default();
        lineages.learn(all_frames.iter().map(|&frames| (None, route(frames))));
        lineages
    }

    fn frames(lineages: &Lineages) -> Vec<usize> {
        lineages.routes.iter().map(Route::frames).collect()
    }

    #[test]
    fn there_is_nothing_to_choose_before_the_first_route() {
        assert_eq!(Lineages::default().choose(&mut Dice::with_state(1)), None);
    }

    #[test]
    fn the_quicker_a_route_the_more_often_it_is_chosen() {
        let lineages = lineages(&[30, 10, 20]);
        let mut dice = Dice::with_state(1);
        let mut times_chosen = [0; 3];
        for _ in 0..1000 {
            let (_, route) = lineages.choose(&mut dice).unwrap();
            times_chosen[route.frames() / 10 - 1] += 1;
        }

        assert!(times_chosen.is_sorted_by(|before, after| before > after), "{times_chosen:?}");
        assert!(times_chosen[2] > 0, "{times_chosen:?}");
    }

    #[test]
    fn a_better_route_takes_the_place_of_the_one_it_comes_from() {
        let mut lineages = lineages(&[10, 20]);

        lineages.learn([(Some(Place(1)), route(15))]);

        assert_eq!(frames(&lineages), [10, 15]);
    }

    #[test]
    fn a_worse_route_is_forgotten() {
        let mut lineages = lineages(&[10, 20]);

        lineages.learn([(Some(Place(0)), route(15))]);

        assert_eq!(frames(&lineages), [10, 20]);
    }

    #[test]
    fn what_is_learnt_at_the_same_time_does_not_move_the_places() {
        let mut lineages = lineages(&[10, 20]);

        lineages.learn([(None, route(5)), (Some(Place(1)), route(8)), (Some(Place(0)), route(9))]);

        assert_eq!(frames(&lineages), [5, 8, 9]);
    }
}
