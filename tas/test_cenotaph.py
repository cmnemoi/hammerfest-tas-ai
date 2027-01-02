"""The contrée « Le Cénotaphe de Byakuren »: what it takes to finish it."""

from cenotaph import describe_entrance_of_the_room, file_of_the_room, level_file
from entrance import Entrance
from levels import enemies_of


def test_the_enemies_of_a_room_have_their_names():
    assert enemies_of(file_of_the_room(1)) == {(9, 23): "cherry"}
    assert enemies_of(file_of_the_room(3)) == {(2, 20): "pineapple"}


def test_the_levels_before_the_cenotaph_have_no_enemy_to_name():
    entrance_of_the_contree, entrance_of_the_cenotaph, hall = 0, 10, 1

    assert [level_file(level) for level in (entrance_of_the_contree, entrance_of_the_cenotaph, hall)] == [None] * 3


def entered(level):
    before = {
        "igor_x": 196.5,
        "igor_y": -201.0,
        "igor_speed_x": 0.0,
        "igor_speed_y": 0.0,
        "igor_direction": 1.0,
        "igor_fall_start": 60.0,
        "igor_shield": None,
        "cycles_per_frame": 0.8,
        "dice": 77,
        "shake_left": None,
        "shake_power": None,
        "shake_total": None,
        "is_bomb_key_locked": None,
        "is_down_key_locked": None,
        "lives": 0.0,
    }
    return Entrance(level, 66, before, before, is_through_a_portal=False)


def test_the_fast_game_knows_that_igor_has_six_bombs_and_no_life_to_lose():
    entrance = describe_entrance_of_the_room(entered(level=2), options=())

    assert entrance.startswith("level cenotaphe-1 options - igor 196.5 -201.0 ")
    assert entrance.endswith(" lives 0 bombs classic bombs_at_once 6 rolls_at_each_frame 2")


def test_the_fast_game_does_not_play_the_room_that_swaps_the_keys():
    assert describe_entrance_of_the_room(entered(level=6), options=()) == ""
