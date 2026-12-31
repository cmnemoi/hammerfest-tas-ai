"""Igor enters a level where he left the previous one, so the best exit depends on the next level."""

import pytest
from best_route import NoRoute, Passage, best_route

LEFT, RIGHT = "left", "right"


def test_a_slower_exit_wins_when_the_next_level_gains_more():
    passages = [
        Passage(level=11, entry=LEFT, exit=LEFT, seconds=6.0),
        Passage(level=11, entry=LEFT, exit=RIGHT, seconds=6.5),
        Passage(level=12, entry=LEFT, exit=LEFT, seconds=10.0),
        Passage(level=12, entry=RIGHT, exit=LEFT, seconds=8.0),
    ]

    route = best_route(passages, start=LEFT)

    assert [(passage.level, passage.exit) for passage in route] == [(11, RIGHT), (12, LEFT)]


def test_a_slower_exit_loses_when_the_next_level_gains_less():
    passages = [
        Passage(level=11, entry=LEFT, exit=LEFT, seconds=6.0),
        Passage(level=11, entry=LEFT, exit=RIGHT, seconds=6.5),
        Passage(level=12, entry=LEFT, exit=LEFT, seconds=8.2),
        Passage(level=12, entry=RIGHT, exit=LEFT, seconds=8.0),
    ]

    assert [passage.exit for passage in best_route(passages, start=LEFT)] == [LEFT, LEFT]


def test_an_exit_from_which_the_next_level_is_impossible_is_avoided():
    passages = [
        Passage(level=11, entry=LEFT, exit=LEFT, seconds=6.0),
        Passage(level=11, entry=LEFT, exit=RIGHT, seconds=9.0),
        Passage(level=12, entry=RIGHT, exit=LEFT, seconds=8.0),
    ]

    assert [passage.exit for passage in best_route(passages, start=LEFT)] == [RIGHT, LEFT]


def test_the_route_starts_where_igor_arrives():
    passages = [
        Passage(level=11, entry=LEFT, exit=LEFT, seconds=1.0),
        Passage(level=11, entry=RIGHT, exit=RIGHT, seconds=6.0),
    ]

    assert best_route(passages, start=RIGHT) == [passages[1]]


def test_the_levels_are_chained_in_their_order_whatever_the_order_of_the_passages():
    passages = [
        Passage(level=12, entry=RIGHT, exit=LEFT, seconds=8.0),
        Passage(level=11, entry=LEFT, exit=RIGHT, seconds=6.0),
    ]

    assert [passage.level for passage in best_route(passages, start=LEFT)] == [11, 12]


def test_a_missing_link_fails_loudly():
    passages = [
        Passage(level=11, entry=LEFT, exit=LEFT, seconds=6.0),
        Passage(level=12, entry=RIGHT, exit=LEFT, seconds=8.0),
    ]

    with pytest.raises(NoRoute):
        best_route(passages, start=LEFT)
