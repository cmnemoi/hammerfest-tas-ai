mod support;

use support::{level_without_enemies, replay_of};

#[test]
fn igor_walks_brakes_and_falls_like_in_the_real_game() {
    replay_of("walking").igor_moves_like_in_the_real_game();
}

#[test]
fn igor_jumps_like_in_the_real_game() {
    replay_of("jumping").igor_moves_like_in_the_real_game();
}

#[test]
fn igor_bumps_into_the_side_of_a_ledge_like_in_the_real_game() {
    replay_of("jumping_against_a_ledge").igor_moves_like_in_the_real_game();
}

#[test]
fn igor_lands_on_top_of_a_ledge_he_was_crossing_like_in_the_real_game() {
    replay_of("landing_through_a_ledge").igor_moves_like_in_the_real_game();
}

#[test]
fn igor_dies_when_he_falls_out_of_the_level_before_its_last_enemy() {
    let replay = replay_of("falling_out");

    replay.igor_moves_like_in_the_real_game();
    replay.igor_dies();
}

#[test]
fn igor_leaves_a_level_without_enemies_by_falling_out_of_it() {
    let mut game = level_without_enemies();

    game.igor_falls_until_the_end();
    game.igor_has_left();
}
