//! The luck of a level comes from the one before it: its dice, and its best combo. Enemies that die because
//! of the same bomb make a combo, and the next level then draws more letters of CRYSTAL.

#[path = "support/speedrun.rs"]
mod speedrun;

use speedrun::{PlayedLevel, level, played_levels, played_levels_of};

/// The run goes through another dimension there.
const LEVELS_AROUND_THE_CAVE_OF_NAUSEA: [&str; 3] = ["97", "\"97.0\"", "99"];
/// The same run, where objects work.
const SPEEDRUN_WITH_OBJECTS: &str = "../tas/route_rng.json";
const STRAWBERRIES_LEFT_WITH_THEIR_BALL: &str = "tests/recordings/strawberries_left_with_their_ball.json";
/// Something was still moving when Igor left them, and rolled the dice once more.
const LEVELS_LEFT_TOO_EARLY: [&str; 7] = ["32", "33", "39", "54", "83", "86", "87"];
/// Igor leaves Tuberculoz, then the prison, by a door.
const LEVELS_LEFT_BY_A_DOOR: [&str; 2] = ["101", "102"];

#[test]
fn the_best_combo_of_each_level_is_the_one_of_the_real_game() {
    let mut compared = 0;
    for (played, next) in levels_and_their_next_ones() {
        let letters_drawn: usize = read(&next, "letters");
        if letters_drawn > 0 {
            let letters = played.play_again(&level(&played.name)).letters_of_the_next_level();
            assert_eq!(letters, letters_drawn, "after level {}", played.name);
            compared += 1;
        }
    }
    assert!(compared > 50, "only {compared} levels");
}

#[test]
fn the_dice_go_from_one_level_to_the_next_one() {
    let mut compared = 0;
    for (played, next) in levels_and_their_next_ones() {
        let is_an_exception =
            [&LEVELS_LEFT_TOO_EARLY[..], &LEVELS_LEFT_BY_A_DOOR].concat().contains(&played.name.as_str());
        if !is_an_exception {
            let dice = played.play_again(&level(&played.name)).dice();
            assert_eq!(dice, read::<u32>(&next, "dice"), "after level {}", played.name);
            compared += 1;
        }
    }
    assert!(compared > 50, "only {compared} levels");
}

#[test]
fn the_dice_also_go_on_after_an_umbrella() {
    the_dice_go_on_after_each_level_of(SPEEDRUN_WITH_OBJECTS);
}

#[test]
fn strawberries_pass_their_ball_around_when_igor_leaves_them() {
    the_dice_go_on_after_each_level_of(STRAWBERRIES_LEFT_WITH_THEIR_BALL);
}

fn the_dice_go_on_after_each_level_of(file: &str) {
    for (played, next) in played_levels_of(file).iter().zip(&played_levels_of(file)[1..]) {
        if !played.entrance.is_empty() && !LEVELS_LEFT_BY_A_DOOR.contains(&played.name.as_str()) {
            let dice = played.play_again(&level(&played.name)).dice();
            assert_eq!(dice, read::<u32>(next, "dice"), "after level {}", played.name);
        }
    }
}

fn levels_and_their_next_ones() -> impl Iterator<Item = (PlayedLevel, PlayedLevel)> {
    let is_known = |played: &PlayedLevel| {
        !played.entrance.is_empty() && !LEVELS_AROUND_THE_CAVE_OF_NAUSEA.contains(&played.name.as_str())
    };
    played_levels()
        .into_iter()
        .zip(played_levels().into_iter().skip(1))
        .filter(move |(played, _)| is_known(played))
}

fn read<Number: std::str::FromStr>(played: &PlayedLevel, name: &str) -> Number {
    let number = played.entrance.split_whitespace().skip_while(|&word| word != name).nth(1).unwrap();
    number.parse().ok().unwrap()
}
