import pytest
from levels import (
    enemies_of,
    gives_items,
    level_after,
    level_file,
    level_of,
    levels_before,
    place_in_the_game,
    read_level,
)
from order import ORDERS


@pytest.mark.parametrize(("level", "following"), [(0, 10), (10, 11), (97, "97.0"), ("97.0", 99), (103, 104)])
def test_the_run_takes_the_warp_and_the_cave_of_nausea(level, following):
    assert level_after(level) == following


def test_level_98_is_never_played():
    assert 98 not in levels_before(104)
    assert levels_before(99)[-2:] == (97, "97.0")


@pytest.mark.parametrize("name", ["97", "97.0"])
def test_a_level_is_read_as_the_players_write_it(name):
    assert str(read_level(name)) == name


def test_the_cave_of_nausea_has_its_file_in_another_dimension():
    assert level_file("97.0").exists()
    assert place_in_the_game("97.0") == (1, 126)
    assert gives_items("97.0")


@pytest.mark.parametrize(
    ("picture", "level"),
    [
        ({"level": 98.0}, 98),
        ({"level": 97.0, "dimension": 0.0}, 97),
        ({"level": 126.0, "dimension": 1.0}, "97.0"),
        ({"level": 97.0, "level_behind_the_portal": 126.0, "dimension_behind_the_portal": 1.0}, "97.0"),
        ({"level": 103.0, "cycles_before_the_credits": 448.0}, 104),
        ({"level": None}, None),
    ],
)
def test_the_level_that_a_picture_shows(picture, level):
    assert level_of(picture) == level


def test_enemies_of_the_same_kind_have_a_number_in_the_order_in_which_they_appear():
    assert enemies_of(ORDERS["82.2"].level_file) == {
        (6, 14): "litchi 1",
        (16, 11): "litchi 2",
        (18, 17): "kiwi",
        (8, 17): "litchi 3",
        (5, 8): "litchi 4",
    }


def test_enemies_have_their_english_name():
    assert enemies_of(ORDERS["15.11.1"].level_file)[17, 17] == "strawberry"
