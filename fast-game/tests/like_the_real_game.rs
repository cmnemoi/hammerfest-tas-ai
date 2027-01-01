//! Each scene was recorded in the real game. The fast game gets the same keys and must show the
//! same thing at every frame, up to the state of the dice.

mod support;

use support::{level_without_enemies, recordings_of_the_build_folder, replay_of};

#[test]
fn igor_walks_brakes_and_falls() {
    replay_of("walking").is_exactly_like_the_real_game();
}

#[test]
fn igor_jumps() {
    replay_of("jumping").is_exactly_like_the_real_game();
}

#[test]
fn igor_bumps_into_the_side_of_a_ledge() {
    replay_of("jumping_against_a_ledge").is_exactly_like_the_real_game();
}

#[test]
fn igor_lands_on_top_of_a_ledge_he_was_crossing() {
    replay_of("landing_through_a_ledge").is_exactly_like_the_real_game();
}

#[test]
fn igor_dies_when_he_falls_out_of_the_level_before_its_last_enemy() {
    let replay = replay_of("falling_out");

    replay.is_exactly_like_the_real_game();
    replay.igor_dies();
}

#[test]
fn igor_leaves_a_level_without_enemies_by_falling_out_of_it() {
    let mut game = level_without_enemies();

    game.igor_falls_until_the_end();
    game.igor_has_left();
}

#[test]
fn a_green_umbrella_takes_igor_three_levels_further() {
    let replay = replay_of("a_green_umbrella");

    replay.is_exactly_like_the_real_game();
    replay.igor_skips_levels(3);
}

#[test]
fn igor_enters_a_level_with_the_speed_of_his_last_jump() {
    replay_of("entering_while_jumping").is_exactly_like_the_real_game();
}

#[test]
fn the_options_change_how_fast_igor_and_his_enemies_are() {
    replay_of("calm_enemies_without_options").is_exactly_like_the_real_game();
    replay_of("nightmare_only").is_exactly_like_the_real_game();
    replay_of("boost_only").is_exactly_like_the_real_game();
}

#[test]
fn a_combo_in_the_previous_level_changes_the_dice_of_this_one() {
    replay_of("entering_after_a_combo").is_exactly_like_the_real_game();
}

#[test]
fn igor_drops_bombs() {
    replay_of("dropping_bombs").is_exactly_like_the_real_game();
}

#[test]
fn igor_kicks_bombs() {
    replay_of("kicking_bombs").is_exactly_like_the_real_game();
}

#[test]
fn oranges_jump_over_gaps() {
    replay_of("an_orange_jumping_over_gaps").is_exactly_like_the_real_game();
}

#[test]
fn apples_spit_pips() {
    replay_of("an_apple_spitting").is_exactly_like_the_real_game();
}

#[test]
fn apples_climb_down_from_their_platform() {
    replay_of("an_apple_climbing_down").is_exactly_like_the_real_game();
}

#[test]
fn bananas_jump_up_down_and_over_gaps() {
    replay_of("bananas_jumping").is_exactly_like_the_real_game();
}

#[test]
fn a_teleporter_rolls_the_dice_when_igor_lights_it_up() {
    replay_of("a_teleporter_lighting_up").is_exactly_like_the_real_game();
}

#[test]
fn a_teleporter_rolls_the_dice_again_when_igor_lands_near_it() {
    replay_of("landing_near_a_teleporter").is_exactly_like_the_real_game();
}

#[test]
fn igor_loses_his_speed_in_a_teleporter() {
    replay_of("igor_falling_into_a_teleporter").is_exactly_like_the_real_game();
}

#[test]
fn fast_ice_kills_enemies() {
    replay_of("killing_three_enemies_with_ice").is_exactly_like_the_real_game();
}

#[test]
fn slow_ice_knocks_enemies() {
    replay_of("knocking_an_enemy_with_slow_ice").is_exactly_like_the_real_game();
}

#[test]
fn enemies_come_out_of_the_ice_angrier() {
    replay_of("ice_melting").is_exactly_like_the_real_game();
}

#[test]
fn a_lemon_throws_its_zest_towards_igor() {
    let replay = replay_of("a_lemon_throwing_its_zest");

    replay.is_exactly_like_the_real_game();
    replay.igor_dies();
}

#[test]
fn litchis_jump_climb_and_fall_from_their_platforms() {
    replay_of("litchis_wandering").is_exactly_like_the_real_game();
}

#[test]
fn a_black_bomb_only_knocks_a_litchi() {
    replay_of("a_black_bomb_knocking_a_litchi").is_exactly_like_the_real_game();
}

#[test]
fn a_strawberry_throws_its_ball_until_it_comes_back() {
    replay_of("a_strawberry_throwing_its_ball").is_exactly_like_the_real_game();
}

#[test]
fn igor_dies_when_he_touches_a_saw() {
    let replay = replay_of("a_saw_killing_igor");

    replay.is_exactly_like_the_real_game();
    replay.igor_dies();
}

#[test]
fn a_blast_stuns_a_saw_for_a_while() {
    replay_of("a_blast_stunning_a_saw").is_exactly_like_the_real_game();
}

#[test]
fn one_strawberry_knocks_three_litchis_into_the_void() {
    replay_of("the_order_15_11_1").is_exactly_like_the_real_game();
}

#[test]
fn a_crawler_goes_round_the_platforms_and_spits_fire() {
    replay_of("a_crawler_spitting_fire").is_exactly_like_the_real_game();
}

/// It keeps the last picture of its attack, which is a bit wider.
#[test]
fn a_crawler_reaches_further_after_it_spat_fire() {
    replay_of("a_crawler_kills_after_it_spat_fire").is_exactly_like_the_real_game();
}

#[test]
fn a_crawler_killed_while_it_crawls_slows_down_at_once() {
    replay_of("a_crawler_killed_by_ice_while_it_crawls").is_exactly_like_the_real_game();
}

#[test]
fn a_frozen_crawler_lets_its_platform_go() {
    replay_of("a_frozen_crawler_falling").is_exactly_like_the_real_game_until_an_unknown_rule();
}

/// Then it comes a bit later, and misses a bomb.
#[test]
fn a_blue_bomb_makes_the_ball_of_fire_stumble_on_the_platforms() {
    replay_of("a_blue_bomb_near_the_ball_of_fire").is_exactly_like_the_real_game();
}

/// The sparks fly twice.
#[test]
fn a_saw_touches_twice_a_bomb_that_has_just_come_out_of_a_teleporter() {
    replay_of("a_saw_near_a_teleported_bomb").is_exactly_like_the_real_game();
}

/// He is then wide enough to touch a saw when he lands. Later a crawler walks onto spears, and slows down as
/// soon as it dies.
#[test]
fn a_ray_of_bombs_makes_igor_start_his_kick_again() {
    replay_of("a_ray_of_bombs_during_a_kick").is_exactly_like_the_real_game();
}

#[test]
fn a_raspberry_near_a_bomb_goes_elsewhere_in_pieces() {
    replay_of("a_raspberry_going_elsewhere_in_pieces").is_exactly_like_the_real_game();
}

#[test]
fn a_frozen_kiwi_knocks_litchis_above_a_hole_as_in_the_order_82_2() {
    replay_of("the_order_82_2").is_exactly_like_the_real_game();
}

#[test]
fn ice_falls_into_holes_and_knocks_litchis_as_in_the_order_54_12_1g_8() {
    replay_of("the_order_54_12_1G_8").is_exactly_like_the_real_game();
}

#[test]
fn a_black_bomb_pushes_litchis_through_a_wall_as_in_the_order_54_6() {
    replay_of("the_order_54_6").is_exactly_like_the_real_game();
}

#[test]
fn enemies_die_when_they_touch_a_spear() {
    replay_of("an_enemy_dying_on_a_spear").is_exactly_like_the_real_game();
}

#[test]
fn a_bomb_key_held_since_the_previous_level_does_nothing_until_igor_releases_it() {
    replay_of("the_bomb_key_locked_since_the_previous_level").is_exactly_like_the_real_game();
}

#[test]
fn an_object_given_by_the_script_of_a_level_rolls_dice() {
    replay_of("objects_given_by_the_script_of_a_level").is_exactly_like_the_real_game();
}

#[test]
fn an_enemy_born_against_the_border_is_put_back_inside() {
    replay_of("a_whale_born_against_the_border").is_exactly_like_the_real_game();
}

#[test]
fn enemies_come_out_when_igor_passes_under_two_torches() {
    replay_of("an_ambush_under_two_torches").is_exactly_like_the_real_game();
}

#[test]
fn the_nightmare_and_a_hurt_boss_do_not_add_their_anger_to_the_oranges() {
    replay_of("the_oranges_of_a_boss_that_has_been_hurt").is_exactly_like_the_real_game();
}

#[test]
fn a_portal_that_igor_opens_takes_him_once_the_level_is_clear() {
    replay_of("a_portal_that_igor_opens_and_takes").is_exactly_like_the_real_game();
}

#[test]
fn igor_comes_out_of_a_portal_and_takes_two_pairs_of_glasses() {
    replay_of("the_cave_of_nausea").is_exactly_like_the_real_game();
}

#[test]
fn igor_only_takes_glasses_as_he_enters_a_cell() {
    replay_of("igor_falling_on_the_glasses").is_exactly_like_the_real_game();
}

#[test]
fn a_glint_on_a_wall_rolls_dice_while_it_is_dark() {
    replay_of("a_glint").is_exactly_like_the_real_game();
}

#[test]
fn a_floor_opens_under_igor_then_closes_above_him() {
    replay_of("a_floor_opening_then_closing").is_exactly_like_the_real_game();
}

#[test]
fn the_stars_around_a_portal_roll_dice() {
    replay_of("a_portal_sparkling").is_exactly_like_the_real_game();
}

#[test]
fn walking_bombs_explode_instead_of_dying() {
    replay_of("walking_bombs_exploding").is_exactly_like_the_real_game();
}

#[test]
fn pears_throw_bombs_and_walk_back() {
    replay_of("pears_throwing_bombs").is_exactly_like_the_real_game();
}

#[test]
fn a_frozen_lychee_gets_out_of_its_peel() {
    replay_of("a_lychee_losing_its_peel").is_exactly_like_the_real_game();
}

#[test]
fn teleporters_of_the_top_row_only_let_out() {
    replay_of("a_bomb_leaving_by_the_top_of_the_screen").is_exactly_like_the_real_game();
}

/// He is wider when he runs than when he lands.
#[test]
fn a_ball_that_grazes_igor_touches_his_picture() {
    replay_of("a_ball_grazing_igor_as_he_starts_to_run").is_exactly_like_the_real_game();
}

/// It takes him to the next level while every enemy is still alive.
#[test]
fn igor_leaves_level_82_with_the_umbrella() {
    replay_of("the_umbrella_of_level_82").is_exactly_like_the_real_game();
}

#[test]
fn a_silver_trinket_knocks_every_enemy() {
    replay_of("a_trinket_knocking_the_strawberries").is_exactly_like_the_real_game();
}

#[test]
fn strawberries_throw_their_ball_to_each_other() {
    replay_of("strawberries_playing_ball").is_exactly_like_the_real_game();
}

/// It does nothing with the option noeffect, but its stars stop rolling dice.
#[test]
fn a_treasure_stops_shining_when_igor_picks_it_up() {
    replay_of("a_treasure_picked_up").is_exactly_like_the_real_game();
}

#[test]
fn igor_picks_a_treasure_up_from_below() {
    replay_of("a_treasure_picked_up_from_below").is_exactly_like_the_real_game();
}

#[test]
fn a_treasure_without_ground_falls_through_the_level_again_and_again() {
    replay_of("a_treasure_falling_on_igor").is_exactly_like_the_real_game();
}

/// Only the spears are left, so the level is already clear.
#[test]
fn a_cleared_level_gives_no_treasure() {
    replay_of("a_level_with_only_spears").is_exactly_like_the_real_game();
}

/// It starts without enemies, and a script brings them.
#[test]
fn a_cleared_level_gives_no_treasure_even_if_its_enemies_came_late() {
    replay_of("a_cleared_level_whose_enemies_came_late").is_exactly_like_the_real_game();
}

#[test]
fn a_cleared_level_gives_no_letter() {
    replay_of("a_cleared_level_at_the_time_of_a_letter").is_exactly_like_the_real_game();
}

/// Without enemies yet, the level counts as cleared. The letter that it misses does not come later.
#[test]
fn a_level_gives_no_letter_before_its_enemies_come() {
    replay_of("enemies_coming_after_the_first_letter").is_exactly_like_the_real_game();
}

#[test]
fn igor_gains_a_life_from_the_object_of_level_84() {
    replay_of("igor_gains_a_life").is_exactly_like_the_real_game();
}

#[test]
fn small_apricots_come_back_and_gifts_appear_with_time() {
    replay_of("gifts_for_a_slow_igor").is_exactly_like_the_real_game();
}

#[test]
fn igor_picks_a_letter_up() {
    replay_of("a_letter_picked_up").is_exactly_like_the_real_game();
}

#[test]
fn the_enemies_disappear_when_igor_has_every_letter() {
    replay_of("the_last_letter_picked_up").is_exactly_like_the_real_game();
}

#[test]
fn the_peel_of_a_lychee_disappears_at_once() {
    replay_of("lychees_in_one_blast").is_exactly_like_the_real_game();
}

#[test]
fn kiwis_leave_mines_that_wait_for_igor() {
    replay_of("kiwis_leaving_mines").is_exactly_like_the_real_game();
}

#[test]
fn whales_bounce_everywhere() {
    replay_of("whales_bouncing_everywhere").is_exactly_like_the_real_game();
}

#[test]
fn pineapples_shake_the_ground() {
    replay_of("pineapples_shaking_the_ground").is_exactly_like_the_real_game();
}

#[test]
fn red_bombs_throw_everyone_upwards() {
    replay_of("red_bombs").is_exactly_like_the_real_game();
}

#[test]
fn a_slow_igor_makes_the_enemies_angrier() {
    replay_of("a_slow_igor").is_exactly_like_the_real_game();
}

#[test]
fn the_bat_loses_its_three_lives() {
    replay_of("the_bat").is_exactly_like_the_real_game();
}

#[test]
fn igor_dies_when_his_shield_runs_out_near_an_enemy() {
    let replay = replay_of("a_shield_running_out_near_an_enemy");

    replay.is_exactly_like_the_real_game();
    replay.igor_dies();
}

#[test]
fn blue_bombs_drop_enemies_through_their_platform() {
    replay_of("blue_bombs_drop_enemies").is_exactly_like_the_real_game();
}

#[test]
fn a_blue_bomb_makes_the_dead_fall_more_slowly() {
    replay_of("a_blue_bomb_knocking_a_dead_enemy").is_exactly_like_the_real_game();
}

#[test]
fn black_bombs_kill_enemies() {
    replay_of("black_bombs_kill").is_exactly_like_the_real_game();
}

#[test]
fn green_bombs_freeze_enemies_as_soon_as_they_touch_them() {
    replay_of("green_bombs_freeze").is_exactly_like_the_real_game();
}

#[test]
fn the_dice_choose_between_teleporters_of_different_lengths() {
    replay_of("teleporters_of_different_lengths").is_exactly_like_the_real_game();
}

#[test]
fn a_ray_gives_igor_other_bombs() {
    replay_of("crossing_a_ray").is_exactly_like_the_real_game();
}

#[test]
fn oranges_come_out_of_the_bombs_of_tuberculoz() {
    replay_of("tuberculoz_and_its_oranges").is_exactly_like_the_real_game();
}

#[test]
fn tuberculoz_raises_flames_then_the_wind_then_charges() {
    replay_of("the_attacks_of_tuberculoz").is_exactly_like_the_real_game();
}

#[test]
fn a_black_bomb_rolls_dice_for_each_spear_in_its_blast() {
    replay_of("a_black_bomb_among_spears").is_exactly_like_the_real_game();
}

/// It sets the bomb off, and nothing moves it.
#[test]
fn a_black_bomb_rolls_a_die_for_the_ball_of_fire_in_its_blast() {
    replay_of("a_black_bomb_near_the_ball_of_fire").is_exactly_like_the_real_game();
}

#[test]
fn a_bomb_enemy_hit_as_it_was_about_to_jump_down_still_goes_through_the_platform() {
    replay_of("a_bomb_enemy_hit_as_it_was_about_to_jump_down").is_exactly_like_the_real_game();
}

#[test]
fn a_killed_strawberry_keeps_its_ball_until_it_leaves_the_screen() {
    replay_of("a_killed_strawberry_keeping_its_ball").is_exactly_like_the_real_game();
}

/// The second one looks for another player until the dice no longer choose itself.
#[test]
fn a_strawberry_may_give_its_ball_to_the_one_that_has_just_left() {
    replay_of("two_strawberries_leaving_together").is_exactly_like_the_real_game();
}

#[test]
fn a_block_of_ice_does_not_slide_any_more_once_dead() {
    replay_of("a_block_of_ice_dying_as_it_lands").is_exactly_like_the_real_game();
}

#[test]
fn a_kiwi_gets_wider_and_narrower_while_it_spins_in_the_air() {
    replay_of("ice_sliding_into_a_spinning_kiwi").is_exactly_like_the_real_game();
}

#[test]
fn a_saw_throws_sparks_when_it_touches_igor() {
    replay_of("a_saw_sparking_on_a_shield").is_exactly_like_the_real_game();
}

#[test]
fn a_saw_that_wakes_up_goes_on_as_it_did_on_its_last_platform() {
    replay_of("a_saw_waking_up").is_exactly_like_the_real_game();
}

#[test]
fn a_saw_pushes_the_bombs_of_igor_and_shortens_their_fuses() {
    replay_of("a_saw_pushing_bombs").is_exactly_like_the_real_game();
}

#[test]
fn a_saw_pushes_a_bomb_that_leans_from_further_away() {
    replay_of("a_saw_pushing_a_bomb_that_leans").is_exactly_like_the_real_game();
}

#[test]
fn a_saw_leaves_the_mine_of_a_kiwi_alone() {
    replay_of("a_saw_passing_over_a_mine").is_exactly_like_the_real_game();
}

#[test]
fn a_saw_leaves_the_bomb_of_a_pear_alone() {
    replay_of("a_pear_throwing_a_bomb_at_a_saw").is_exactly_like_the_real_game();
}

#[test]
fn a_saw_first_meets_whoever_arrived_first_in_its_cell() {
    replay_of("a_saw_meeting_a_bomb_then_igor").is_exactly_like_the_real_game();
}

/// In the contrée « Le Cénotaphe de Byakuren », as the three next ones.
#[test]
fn bombs_push_a_frozen_cherry_into_the_void_beside_igor() {
    replay_of("the_room_of_the_cherry").is_exactly_like_the_real_game();
}

#[test]
fn igor_goes_through_bumpers_and_teleporters_that_the_script_joins() {
    replay_of("the_room_of_the_strawberry").is_exactly_like_the_real_game();
}

#[test]
fn six_bombs_lift_a_frozen_pineapple_then_igor() {
    replay_of("the_room_of_the_pineapple").is_exactly_like_the_real_game();
}

#[test]
fn igor_climbs_an_empty_shaft_with_bombs_only() {
    replay_of("the_room_of_the_teleporters").is_exactly_like_the_real_game();
}

/// In the contrée « La Grotte des Héros », as the eight next ones.
#[test]
fn igor_comes_one_frame_after_the_enemies_when_the_game_starts() {
    replay_of("the_first_frames_of_a_game").is_exactly_like_the_real_game();
}

#[test]
fn torches_hung_by_the_recent_editor_flicker_too() {
    replay_of("torches_of_the_recent_editor").is_exactly_like_the_real_game();
}

#[test]
fn an_object_given_at_the_start_moves_before_the_enemies() {
    replay_of("an_object_given_before_the_enemies").is_exactly_like_the_real_game();
}

#[test]
fn a_crawler_does_not_leave_by_the_top_of_the_screen() {
    replay_of("a_crawler_at_the_top_of_the_screen").is_exactly_like_the_real_game();
}

/// By less than one pixel: its picture gets taller and smaller.
#[test]
fn a_green_bomb_explodes_as_soon_as_ice_grazes_it() {
    replay_of("a_green_bomb_grazed_by_ice").is_exactly_like_the_real_game();
}

/// It burns nobody yet.
#[test]
fn the_ball_of_fire_sets_off_a_green_bomb_while_it_still_rises() {
    replay_of("a_green_bomb_near_the_rising_ball_of_fire").is_exactly_like_the_real_game();
}

/// The other bombs explode again when a saw touches their blast.
#[test]
fn a_green_bomb_only_explodes_once() {
    replay_of("a_saw_touches_the_blast_of_a_green_bomb").is_exactly_like_the_real_game();
}

/// It walks above a platform of the second row, and does not see that it ends.
#[test]
fn a_crawler_on_the_first_row_goes_straight_on_when_its_platform_ends() {
    replay_of("a_crawler_that_goes_straight_on_at_the_top").is_exactly_like_the_real_game();
}

/// The deluxe mode of the official game corrects this bug, and so do some contrées.
#[test]
fn a_fruit_stuck_in_a_column_looks_around_again() {
    replay_of("a_fruit_stuck_in_a_column").is_exactly_like_the_real_game();
    replay_of("a_fruit_stuck_in_a_column_of_level_81").is_exactly_like_the_real_game();
}

#[test]
fn igor_breaks_nothing_when_a_blast_throws_him_into_a_corner() {
    replay_of("igor_thrown_into_a_corner").is_exactly_like_the_real_game();
}

/// Its slow sideways drift stops at once.
#[test]
fn a_strawberry_waits_longer_for_a_ball_thrown_almost_straight_down() {
    replay_of("a_ball_thrown_almost_straight_down").is_exactly_like_the_real_game();
}

#[test]
fn a_leaning_bomb_is_taller_for_the_ball_of_fire() {
    replay_of("the_fire_reaches_a_leaning_bomb").is_exactly_like_the_real_game();
}

#[test]
fn a_crawler_hit_by_a_blue_bomb_only_falls_through_one_platform() {
    replay_of("a_crawler_hit_by_a_blue_bomb").is_exactly_like_the_real_game();
}

#[test]
fn a_green_bomb_explodes_as_soon_as_a_saw_touches_it() {
    replay_of("a_saw_touches_a_green_bomb").is_exactly_like_the_real_game();
}

/// With the option « Explosifs instables », as the six next ones.
#[test]
fn igor_is_thrown_by_his_own_bombs() {
    replay_of("an_unstable_bomb_throwing_igor").is_exactly_like_the_real_game();
}

#[test]
fn an_unstable_mine_reaches_further() {
    replay_of("an_unstable_mine_reaching_further").is_exactly_like_the_real_game();
}

#[test]
fn the_unstable_bombs_of_a_pear_reach_further() {
    replay_of("an_unstable_bomb_of_a_pear").is_exactly_like_the_real_game();
}

#[test]
fn an_unstable_walking_bomb_reaches_further() {
    replay_of("an_unstable_walking_bomb").is_exactly_like_the_real_game();
}

#[test]
fn a_pineapple_shakes_further_when_the_explosives_are_unstable() {
    replay_of("a_pineapple_among_unstable_explosives").is_exactly_like_the_real_game();
}

#[test]
fn a_bomb_opens_a_portal_that_takes_igor() {
    replay_of("an_unstable_bomb_opening_a_portal").is_exactly_like_the_real_game();
}

#[test]
fn igor_goes_through_a_roof_when_a_bomb_throws_him_hard_enough() {
    replay_of("an_unstable_bomb_throwing_igor_through_a_roof").is_exactly_like_the_real_game();
}

/// With the option « Ninjutsu », as the two next ones.
#[test]
fn the_enemies_vanish_when_the_one_with_the_skull_dies() {
    replay_of("a_skull_emptying_the_level").is_exactly_like_the_real_game();
}

#[test]
fn igor_dies_when_he_kills_an_enemy_with_a_heart() {
    replay_of("a_heart_killing_igor_in_spite_of_his_shield").is_exactly_like_the_real_game();
}

#[test]
fn another_dimension_has_as_many_hearts_as_the_level_that_igor_left() {
    replay_of("the_hearts_of_another_dimension").is_exactly_like_the_real_game();
}

#[test]
fn igor_stands_where_a_wall_has_gone_away() {
    replay_of("a_wall_going_away_from_its_platform").is_exactly_like_the_real_game();
}

#[test]
#[ignore = "needs the recordings made by tas/record_scenes.py in build/recordings"]
fn random_games_are_all_the_same() {
    let has_failed = |name: &String| {
        println!("{name}");
        let check = || replay_of(name).is_exactly_like_the_real_game_until_an_unknown_rule();
        std::panic::catch_unwind(check).is_err()
    };
    let recordings = recordings_of_the_build_folder();
    let wrong: Vec<&String> = recordings.iter().filter(|name| has_failed(name)).collect();
    assert!(wrong.is_empty(), "{} out of {} are different: {wrong:#?}", wrong.len(), recordings.len());
}
