//! The options of the game that a player chooses before a run. The speeds are those of the game's source.

use fast_game::Options;

const LIVES: u32 = 6;

#[test]
fn each_option_makes_igor_faster_and_both_even_more() {
    assert_same_speed(options("-").igor_speed(), 4.3);
    assert_same_speed(options("nightmare").igor_speed(), 4.3 * 1.3);
    assert_same_speed(options("boost").igor_speed(), 4.3 * 1.3);
    assert_same_speed(options("nightmare,boost").igor_speed(), 4.3 * 1.6);
}

#[test]
fn only_nightmare_makes_the_enemies_angry_from_the_start() {
    assert_eq!(options("nightmare").anger_of_the_enemies_at_first(), 1);
    assert_eq!(options("boost").anger_of_the_enemies_at_first(), 0);
}

#[test]
fn an_option_whose_rules_are_not_known_is_refused() {
    let error = "nightmare,mirror,noeffect".parse::<Options>().unwrap_err();

    assert_eq!(error.to_string(), "the rules of the option mirror are not known");
}

#[test]
fn the_objects_have_effects_unless_the_player_refuses_them() {
    assert!("nightmare,boost".parse::<Options>().unwrap().objects_have_effects);
    assert!(!"nightmare,boost,noeffect".parse::<Options>().unwrap().objects_have_effects);
}

#[test]
fn the_explosives_are_only_unstable_when_the_player_asks_for_it() {
    assert!(options("nightmare,boost,bombexpert").unstable_explosives);
    assert!(!options("nightmare,boost").unstable_explosives);
}

#[test]
fn only_a_ninja_has_skulls_and_hearts() {
    assert!(options("nightmare,boost,ninja").ninjutsu);
    assert!(!options("nightmare,boost").ninjutsu);
}

#[test]
fn nightmare_leaves_less_time_before_the_enemies_get_angrier() {
    let cycles = |names| options(names).cycles_before_the_hurry_up(LIVES, 0).round();

    assert_eq!((cycles("nightmare"), cycles("boost")), (696.0, 974.0));
}

fn options(names: &str) -> Options {
    format!("{names},noeffect").parse().unwrap()
}

#[track_caller]
fn assert_same_speed(speed: f64, expected: f64) {
    assert!((speed - expected).abs() < 1e-12, "{speed} instead of {expected}");
}

#[test]
fn the_enemies_get_angry_sooner_when_igor_has_more_lives() {
    let cycles = |lives| Options::default().cycles_before_the_hurry_up(lives, 0).round();

    assert_eq!([cycles(3), cycles(6), cycles(12)], [1120.0, 974.0, 772.0]);
}
