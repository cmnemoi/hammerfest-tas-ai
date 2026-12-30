mod support;

use support::replay_of;

#[test]
fn igor_walks_brakes_and_falls_like_in_the_real_game() {
    replay_of("walking").igor_moves_like_in_the_real_game();
}

#[test]
fn igor_jumps_like_in_the_real_game() {
    replay_of("jumping").igor_moves_like_in_the_real_game();
}
