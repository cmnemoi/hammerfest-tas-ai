import pytest
from levels import (
    THROUGH_DIFFILAND,
    WITH_UMBRELLAS,
    WITHOUT_OBJECTS,
    enemies_of,
    gives_items,
    is_in_another_dimension,
    itinerary_of,
    level_after,
    level_file,
    level_of,
    place_in_the_game,
    read_level,
)
from order import ORDERS


@pytest.mark.parametrize(("level", "following"), [(0, 10), (10, 11), (97, "97.0"), ("97.0", 99), (103, 104)])
def test_the_run_takes_the_warp_and_the_cave_of_nausea(level, following):
    assert level_after(level) == following


@pytest.mark.parametrize(("level", "following"), [(0, 10), (10, 13), (28, 30), (30, 31), (97, 100), (103, 104)])
def test_umbrellas_skip_levels_but_never_a_boss(level, following):
    assert WITH_UMBRELLAS.after(level) == following


@pytest.mark.parametrize(("level", "levels_to_skip"), [(10, (3,)), (28, (2, 3)), (37, (3,)), (30, ()), (103, ())])
def test_an_umbrella_that_would_go_past_a_boss_stops_there(level, levels_to_skip):
    assert WITH_UMBRELLAS.levels_to_skip_from(level) == levels_to_skip


@pytest.mark.parametrize(
    ("level", "following"), [(0, 1), (2, 5), (6, "6.0"), ("6.0", "6.1"), ("6.1", "82.0"), ("82.4", 83), (89, 90)]
)
def test_unstable_explosives_lead_through_diffiland(level, following):
    assert THROUGH_DIFFILAND.after(level) == following


@pytest.mark.parametrize(("level", "levels_to_skip"), [(2, (3,)), ("82.0", (3,)), ("82.3", (1, 2, 3)), (86, (3,))])
def test_an_umbrella_never_leaves_its_contree(level, levels_to_skip):
    assert THROUGH_DIFFILAND.levels_to_skip_from(level) == levels_to_skip


@pytest.mark.parametrize(
    ("options", "itinerary"),
    [(["boost", "noeffect"], WITHOUT_OBJECTS), ([], WITH_UMBRELLAS), (["boost", "bombexpert"], THROUGH_DIFFILAND)],
)
def test_the_options_choose_the_way(options, itinerary):
    assert itinerary_of(options) == itinerary


def test_level_98_is_never_played():
    assert 98 not in WITHOUT_OBJECTS.before(104)
    assert WITHOUT_OBJECTS.before(99)[-2:] == (97, "97.0")


@pytest.mark.parametrize("name", ["97", "97.0"])
def test_a_level_is_read_as_the_players_write_it(name):
    assert str(read_level(name)) == name


def test_the_cave_of_nausea_has_its_file_in_another_dimension():
    assert level_file("97.0").exists()
    assert place_in_the_game("97.0") == (1, 126)
    assert gives_items("97.0")


@pytest.mark.parametrize(("level", "place"), [("6.0", (1, 34)), ("6.1", (1, 35)), ("82.0", (1, 36)), ("82.4", (1, 40))])
def test_the_levels_of_the_other_dimensions_follow_each_other(level, place):
    assert place_in_the_game(level) == place


@pytest.mark.parametrize(("level", "expected"), [(6, False), ("6.0", True), ("97.0", True)])
def test_only_some_levels_are_in_another_dimension(level, expected):
    assert is_in_another_dimension(level) is expected


def test_an_empty_level_separates_the_contrees():
    assert enemies_of(level_file("6.1")) == {}
    assert not gives_items("6.1")
    assert enemies_of(level_file("82.3"))[13, 10] == "pear 1"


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
