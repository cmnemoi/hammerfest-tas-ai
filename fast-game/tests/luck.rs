//! The way Igor leaves a level decides which object the next one hides.

#[path = "support/speedrun.rs"]
mod speedrun;

use fast_game::{LuckEffort, Route, Wish, make_a_wish_come_true, treasure_of};
use speedrun::{leave, level, played_levels};

const EFFORT: LuckEffort =
    LuckEffort { changes_tried: 3000, most_frames_lost: 20, routes_wanted: 3, seed: 0 };

#[test]
fn igor_leaves_a_boss_with_the_luck_of_an_umbrella() {
    let (level_30, level_31) = (level("30"), level("31"));
    let known = played_levels().into_iter().find(|played| played.name == "30").unwrap();
    let entrance = known.entrance.parse().unwrap();
    let route = Route { keys: known.keys, bombs_for_nothing: 0 };
    let wish = Wish { next_level: &level_31, levels_to_skip: vec![1, 2, 3] };

    let routes = make_a_wish_come_true(std::slice::from_ref(&route), &level_30, entrance, &wish, EFFORT);

    assert_ne!(routes, []);
    for lucky in &routes {
        let game = leave(&level_30, entrance, &lucky.keys);
        let treasure = treasure_of(&level_31, game.letters_of_the_next_level(), game.dice()).unwrap();
        assert!(treasure.levels_skipped().is_some(), "{treasure:?}");
        assert!(lucky.frames() <= route.frames() + EFFORT.most_frames_lost);
    }
}
