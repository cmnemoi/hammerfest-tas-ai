//! The luck of a level comes from the one before it: its dice, and its best combo. Enemies that die because
//! of the same bomb make a combo, and the next level then draws more letters of CRISTAL.

#[path = "support/speedrun.rs"]
mod speedrun;

use fast_game::{Entrance, Inheritance};
use speedrun::{CAVE_OF_NAUSEA, PlayedLevel, level, played_levels, played_levels_of};

/// The run goes through another dimension there.
const LEVELS_AROUND_THE_CAVE_OF_NAUSEA: [&str; 3] = ["97", CAVE_OF_NAUSEA, "99"];
/// The same run, where objects work.
const SPEEDRUN_WITH_OBJECTS: &str = "../tas/route_rng.json";
const STRAWBERRIES_LEFT_WITH_THEIR_BALL: &str = "tests/recordings/strawberries_left_with_their_ball.json";
const TORCHES_BURNING_WHILE_IGOR_LEAVES: &str = "tests/recordings/torches_burning_while_igor_leaves.json";
const A_GLINT_GOING_OUT_AS_ITS_LEVEL_GOES_AWAY: &str =
    "tests/recordings/a_glint_going_out_as_its_level_goes_away.json";
const A_TORCH_BURNING_AS_ITS_LEVEL_GOES_AWAY: &str =
    "tests/recordings/a_torch_burning_as_its_level_goes_away.json";
/// Each level left another way than in the speedrun, then how Igor enters the next one.
const PORTALS_TAKING_IGOR: &str = "tests/recordings/portals_taking_igor.json";
/// The run that goes through a portal to a bonus room, where there is another one.
const ANY_PERCENT: &str = "../tas/route_any.json";
const LEVELS_LEFT_BY_A_PORTAL: [&str; 2] = ["97", CAVE_OF_NAUSEA];
/// Their enemies die in the order in which they appear.
const LEVELS_WITH_A_CRYSTAL: [&str; 12] =
    ["19", "26", "31", "40", "42", "46", "50", "52", "53", "60", "97", CAVE_OF_NAUSEA];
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
        if !LEVELS_LEFT_BY_A_DOOR.contains(&played.name.as_str()) {
            let inheritance = played.play_again(&level(&played.name)).inheritance();
            let dice = inheritance.dice_at_the_start_of(&level(&next.name));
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

#[test]
fn torches_still_burn_when_igor_leaves_them() {
    the_dice_go_on_after_each_level_of(TORCHES_BURNING_WHILE_IGOR_LEAVES);
}

#[test]
fn a_torch_may_burn_once_more_as_its_level_goes_away() {
    the_dice_go_on_after_each_level_of(A_TORCH_BURNING_AS_ITS_LEVEL_GOES_AWAY);
}

#[test]
fn a_glint_may_go_out_as_its_level_goes_away() {
    the_dice_go_on_after_each_level_of(A_GLINT_GOING_OUT_AS_ITS_LEVEL_GOES_AWAY);
}

fn the_dice_go_on_after_each_level_of(file: &str) {
    for (played, next) in played_levels_of(file).iter().zip(&played_levels_of(file)[1..]) {
        if !played.entrance.is_empty() && !LEVELS_LEFT_BY_A_DOOR.contains(&played.name.as_str()) {
            let inheritance = played.play_again(&level(&played.name)).inheritance();
            let dice = inheritance.dice_at_the_start_of(&level(&next.name));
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

#[test]
fn igor_enters_the_next_level_as_he_left_the_one_before() {
    let mut compared = 0;
    for (played, next) in levels_and_their_next_ones() {
        let entrance: Entrance = next.entrance.parse().unwrap();
        let inheritance = played.play_again(&level(&played.name)).inheritance();
        if inheritance.keeps_igor_in_his_column(&entrance) {
            assert_eq!(inheritance.facing, entrance.facing, "after level {}", played.name);
            assert_eq!(inheritance.locked_keys, entrance.locked_keys, "after level {}", played.name);
            assert_eq!(inheritance.is_shielded, entrance.shield_left > 0.0, "after level {}", played.name);
            compared += 1;
        }
    }
    assert!(compared > 85, "only {compared} levels");
}

#[test]
fn another_inheritance_only_changes_what_is_different() {
    let (played, next) = levels_and_their_next_ones().next().unwrap();
    let recorded: Entrance = next.entrance.parse().unwrap();
    let usual = played.play_again(&level(&played.name)).inheritance();
    let other = Inheritance { dice: usual.dice + 1, x: usual.x - 20.0, ..usual };

    let entrance = other.entrance_instead_of(usual, recorded, &level(&next.name));

    assert_eq!(entrance.dice, recorded.dice + 1);
    assert!((entrance.position.x - (recorded.position.x - 20.0)).abs() < 1e-6);
    assert_eq!(entrance.shaking, recorded.shaking);
    assert!((entrance.shield_left - recorded.shield_left).abs() < f64::EPSILON);
}

#[test]
fn the_portals_of_the_next_level_change_the_dice_of_another_inheritance() {
    let (played, next) = levels_and_their_next_ones().find(|(_, next)| next.name == "33").unwrap();
    let recorded: Entrance = next.entrance.parse().unwrap();
    let inheritance = played.play_again(&level(&played.name)).inheritance();
    let usual = Inheritance { dice: inheritance.dice + 1, ..inheritance };
    let with_other_dice = Entrance { dice: recorded.dice + 1, ..recorded };

    let entrance = inheritance.entrance_instead_of(usual, with_other_dice, &level(&next.name));

    assert_eq!(entrance.dice, recorded.dice);
}

#[test]
fn a_level_goes_on_while_a_portal_pulls_igor() {
    for left in played_levels_of(PORTALS_TAKING_IGOR).chunks(2) {
        let [played, next] = left else { panic!("a level without the next one") };
        igor_enters_as_in_the_real_game(played, next);
    }
    let speedrun = played_levels();
    for (played, next) in speedrun.iter().zip(&speedrun[1..]) {
        if LEVELS_LEFT_BY_A_PORTAL.contains(&played.name.as_str()) {
            igor_enters_as_in_the_real_game(played, next);
        }
    }
}

fn igor_enters_as_in_the_real_game(played: &PlayedLevel, next: &PlayedLevel) {
    let speedrun = played_levels();
    let place = speedrun.iter().position(|level| level.name == played.name).unwrap();
    let usual = speedrun[place].play_again(&level(&played.name)).inheritance();
    let usual_entrance: Entrance = speedrun[place + 1].entrance.parse().unwrap();
    let inheritance = played.play_again(&level(&played.name)).inheritance();

    let entrance = inheritance.entrance_instead_of(usual, usual_entrance, &level(&next.name));

    let real: Entrance = next.entrance.parse().unwrap();
    assert_eq!(entrance.shaking, real.shaking, "after level {}", played.name);
    let dice = inheritance.dice_at_the_start_of(&level(&next.name));
    assert_eq!(dice, real.dice, "after level {}", played.name);
    assert_eq!(entrance.facing, real.facing, "after level {}", played.name);
    assert_eq!(entrance.locked_keys, real.locked_keys, "after level {}", played.name);
    let is_as_fast = (entrance.velocity.y - real.velocity.y).abs() < 1e-6;
    assert!(
        is_as_fast,
        "after level {}: {:?} instead of {:?}",
        played.name, entrance.velocity, real.velocity
    );
}

#[test]
fn the_portals_of_a_bonus_room_sparkle_before_igor_comes_out_of_one() {
    let run = played_levels_of(ANY_PERCENT);
    let (played, next) = run.iter().zip(&run[1..]).find(|(played, _)| played.name == "6").unwrap();

    let inheritance = played.play_again(&level(&played.name)).inheritance();

    assert_eq!(inheritance.dice_at_the_start_of(&level(&next.name)), read::<u32>(next, "dice"));
}

#[test]
fn a_level_gives_a_crystal_when_its_enemies_die_in_order() {
    for played in played_levels().iter().filter(|played| !played.entrance.is_empty()) {
        let gives_one = played.play_again(&level(&played.name)).has_given_a_crystal();
        assert_eq!(gives_one, LEVELS_WITH_A_CRYSTAL.contains(&played.name.as_str()), "level {}", played.name);
    }
}
