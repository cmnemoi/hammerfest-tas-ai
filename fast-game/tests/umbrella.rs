//! With enough luck, Igor finds an umbrella in each level, and only has to wait for it.

#[path = "support/speedrun.rs"]
mod speedrun;

use std::collections::HashSet;

use fast_game::{Entrance, Route, UmbrellaEffort, Wish, find_umbrella_routes, treasure_of};
use speedrun::{leave, level};

const RECORDING_OF_AN_UMBRELLA: &str = include_str!("recordings/a_green_umbrella.txt");
const FRAMES_BEFORE_THE_UMBRELLA: usize = 320;
const ONE_ROUND: UmbrellaEffort =
    UmbrellaEffort { games_kept: 60, explorations_in_a_round: 4, rounds: 1, routes_wanted: 5, seed: 0 };

#[test]
fn igor_leaves_as_soon_as_the_umbrella_appears() {
    let level = level("10");

    let routes = find_umbrella_routes(&level, entrance(), None, ONE_ROUND);

    assert_eq!(routes.iter().map(Route::frames).min(), Some(FRAMES_BEFORE_THE_UMBRELLA));
    for route in &routes {
        assert_eq!(leave(&level, entrance(), &route.keys).levels_skipped(), Some(3));
    }
}

#[test]
fn igor_can_wish_for_the_next_umbrella_too() {
    let (level, next_level) = (level("10"), level("13"));
    let wish = Wish { next_level: &next_level, levels_to_skip: vec![1, 2, 3] };

    let routes = find_umbrella_routes(&level, entrance(), Some(&wish), ONE_ROUND);

    assert_ne!(routes, []);
    for route in &routes {
        let treasure = treasure_of(&next_level, 1, leave(&level, entrance(), &route.keys).dice()).unwrap();
        assert!(treasure.levels_skipped().is_some(), "{treasure:?}");
    }
}

/// So that the next level has as many different fates.
#[test]
fn each_route_leaves_other_dice() {
    let level = level("10");
    let effort = UmbrellaEffort { routes_wanted: 40, ..ONE_ROUND };

    let routes = find_umbrella_routes(&level, entrance(), None, effort);

    let dice: HashSet<u32> =
        routes.iter().map(|route| leave(&level, entrance(), &route.keys).dice()).collect();
    assert_eq!((routes.len(), dice.len()), (40, 40));
}

#[test]
fn there_is_no_route_when_the_level_hides_something_else() {
    let mut entrance = entrance();
    entrance.dice = 1_662_076_203;

    assert_eq!(find_umbrella_routes(&level("10"), entrance, None, ONE_ROUND), []);
}

fn entrance() -> Entrance {
    RECORDING_OF_AN_UMBRELLA.lines().next().unwrap().parse().unwrap()
}
