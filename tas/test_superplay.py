"""What the superplays of the contrées of the players have in common."""

import pytest
from contree import ContreeMissed
from play import RUNS
from superplay import describe_arrival_in_a_contree
from superplays import SUPERPLAYS
from test_grotte import entered, seen


def test_each_superplay_is_a_run_of_the_project():
    for name, superplay in SUPERPLAYS.items():
        assert RUNS[name].route == superplay.route


def test_each_superplay_is_played_with_the_boost():
    assert {superplay.options for superplay in SUPERPLAYS.values()} == {("boost",)}


def test_a_superplay_tells_when_igor_does_not_go_everywhere():
    grotte = SUPERPLAYS["grotte_des_heros"]

    with pytest.raises(ContreeMissed, match="never enters level 3"):
        grotte.tell(None, [seen(level) for level in (0, 1, 2, 4)])


def test_the_itinerary_of_a_superplay_is_the_one_of_its_route():
    for superplay in SUPERPLAYS.values():
        levels = [route.level for route in superplay.read_route().levels]

        assert [superplay.itinerary.after(level) for level in levels[:-1]] == levels[1:]


def test_the_fast_game_knows_the_lives_and_the_bombs_of_igor_in_a_contree():
    arrival = describe_arrival_in_a_contree(entered(level=3), ("boost",), level="grotte-3", rules="bombs_at_once 3")

    assert arrival.startswith("level grotte-3 options boost igor 196.5 -201.0 ")
    assert arrival.endswith(" letters 0 rolls 0 shake 0.0 0.0 0.0 lives 16 bombs_at_once 3")
