"""The contrée « La Citadelle du Jugement »: where Igor goes, and who he meets there."""

import pytest
from citadelle import PLACES, describe_entrance_of_the_level, level_file
from contree import ContreeMissed, check_contree
from levels import enemies_of
from test_grotte import entered

CITADELLE, END = 0, 1


def seen(level, dimension=CITADELLE):
    return {"level": level, "dimension": dimension, "igor_is_dying": False}


def test_igor_goes_through_21_levels_then_to_the_room_of_the_end():
    levels, end_of_the_game = [seen(level) for level in range(21)], [seen(1, END) | {"saved_scores": 1.0}] * 24

    frames = check_contree([*levels, seen(1, END), seen(1, END), *end_of_the_game], PLACES)

    assert len(frames) == 22
    assert list(frames)[-2:] == ["level 20", "the end"]
    assert frames["the end"] == 2


def test_igor_who_waits_in_the_room_of_the_end_has_not_finished():
    with pytest.raises(ContreeMissed, match="stays in the end"):
        check_contree([*(seen(level) for level in range(21)), seen(1, END)], PLACES)


def test_the_enemies_of_a_level_have_english_names():
    enemies = enemies_of(level_file(15)).values()

    assert {"whale", "orange", "cherry", "apple", "crawler"} <= set(enemies)


def test_the_fast_game_knows_that_igor_has_three_bombs():
    entrance = describe_entrance_of_the_level(entered(level=3), options=("boost",))

    assert entrance.startswith("level citadelle-3 options boost igor 196.5 -201.0 ")
    assert entrance.endswith(" lives 16 bombs_at_once 3")


def test_igor_leaves_the_last_level_through_its_portal():
    assert describe_entrance_of_the_level(entered(level=20), options=()).endswith(" leaves_by portal")
