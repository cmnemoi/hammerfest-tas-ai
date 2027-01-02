"""The contrée « La Grotte des Héros »: where Igor goes, and who he meets there."""

import pytest
from contree import ContreeMissed, check_contree
from entrance import Entrance
from grotte import PLACES, describe_entrance_of_the_level, level_file
from levels import enemies_of

PITS, ASCENSION = 0, 1


def seen(level, dimension=PITS):
    return {"level": level, "dimension": dimension, "igor_is_dying": False}


def test_igor_goes_through_22_levels_then_climbs_to_the_throne():
    levels, rooms = [seen(level) for level in range(22)], [seen(room, ASCENSION) for room in range(1, 5)]
    end_of_the_game = [seen(21)] * 24

    frames = check_contree([*levels, *rooms, *end_of_the_game], PLACES)

    assert len(frames) == 26
    assert list(frames)[-5:] == ["level 21", "ascension 1", "ascension 2", "ascension 3", "ascension 4"]
    assert frames["level 21"] == 1


def test_igor_who_waits_on_the_throne_has_not_finished():
    levels, rooms = [seen(level) for level in range(22)], [seen(room, ASCENSION) for room in range(1, 5)]

    with pytest.raises(ContreeMissed, match="stays in ascension 4"):
        check_contree([*levels, *rooms], PLACES)


def test_the_enemies_of_a_level_have_english_names():
    enemies = enemies_of(level_file(12)).values()

    assert {"lemon", "kiwi", "pear", "saw 1", "crawler 4"} <= set(enemies)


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
        "lives": 16.0,
    }
    return Entrance(level, 66, before, before, is_through_a_portal=False)


def test_the_fast_game_knows_that_igor_has_three_bombs():
    entrance = describe_entrance_of_the_level(entered(level=3), options=())

    assert entrance.startswith("level grotte-3 options - igor 196.5 -201.0 ")
    assert entrance.endswith(" lives 16 bombs_at_once 3")


def test_the_fast_game_cannot_play_the_last_level_and_its_ascension():
    assert describe_entrance_of_the_level(entered(level=21), options=()) == ""
