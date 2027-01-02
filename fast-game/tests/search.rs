//! A route is worth nothing if it does not lead out of the level when it is played.

use std::path::Path;

use fast_game::{Effort, Entrance, Game, Heuristics, Level, Outcome, Route, find_routes};

const LEVEL_10: &str = "../hammerfest-tas/games/hammerfest-deluxe/src/levels/adventure/level010.lvl";
const RECORDING_OF_LEVEL_10: &str = include_str!("recordings/killing_three_enemies_with_ice.txt");
const LITTLE_EFFORT: Effort = Effort {
    tasks_in_a_round: 16,
    rounds: 4,
    longest_route: 400,
    improvements_tried: 100,
    routes_wanted: 3,
    heuristics: Heuristics::NONE,
    seed: 0,
};

fn level_without_enemies() -> Level {
    Level::parse(&format!("<plateformes>{}</plateformes>", "0".repeat(500))).unwrap()
}

fn entrance() -> Entrance {
    RECORDING_OF_LEVEL_10.lines().next().unwrap().parse().unwrap()
}

fn frames_to_leave(level: &Level, route: &Route) -> Option<usize> {
    let mut game = Game::start(level, entrance());
    for (place, &keys) in route.keys.iter().enumerate() {
        game.play(keys);
        if game.outcome() == Outcome::Left {
            return Some(place + 1);
        }
    }
    None
}

#[test]
fn nothing_is_quicker_than_falling_through_an_empty_level() {
    let level = level_without_enemies();
    let falling = Route { keys: vec!["-".parse().unwrap(); 400], bombs_for_nothing: 0 };

    let routes = find_routes(&level, entrance(), LITTLE_EFFORT);

    assert_eq!(Some(routes[0].frames()), frames_to_leave(&level, &falling));
}

#[test]
fn every_route_leaves_a_level_full_of_enemies_on_its_last_frame() {
    let level = Level::load(Path::new(LEVEL_10)).unwrap();

    let routes = find_routes(&level, entrance(), LITTLE_EFFORT);

    assert_ne!(routes, []);
    for route in routes {
        assert_eq!(frames_to_leave(&level, &route), Some(route.frames()));
    }
}

#[test]
fn the_quickest_route_comes_first() {
    let level = Level::load(Path::new(LEVEL_10)).unwrap();

    let routes = find_routes(&level, entrance(), LITTLE_EFFORT);

    assert!(routes.is_sorted_by_key(Route::frames));
}

#[test]
fn the_same_effort_always_finds_the_same_routes() {
    let level = Level::load(Path::new(LEVEL_10)).unwrap();

    assert_eq!(
        find_routes(&level, entrance(), LITTLE_EFFORT),
        find_routes(&level, entrance(), LITTLE_EFFORT)
    );
}

#[test]
fn a_level_that_needs_more_time_than_allowed_has_no_route() {
    let level = Level::load(Path::new(LEVEL_10)).unwrap();
    let too_short = Effort { longest_route: 30, ..LITTLE_EFFORT };

    assert_eq!(find_routes(&level, entrance(), too_short), []);
}
