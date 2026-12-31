"""How long the search needs, failures included, to find routes as good as those of a reference."""

import pytest
from time_to_target import describe, times_to_target

NO_ROUTE = "-"


def measures(*frames, level=11, entrance=0):
    return "\n".join(f"{level} {entrance} {seed} {each}" for seed, each in enumerate(frames))


def test_the_target_of_an_entrance_is_the_median_route_of_the_reference():
    times = times_to_target(measures(200, 210, 300), measures(210, 210), seconds_per_search=0.5)

    assert times == {"11": 0.5}


def test_a_search_that_succeeds_half_of_the_time_takes_twice_as_long():
    times = times_to_target(measures(200), measures(200, 201, NO_ROUTE, 190), seconds_per_search=0.5)

    assert times == {"11": 1.0}


def test_each_entrance_has_its_own_target():
    reference = "\n".join([measures(200, entrance=0), measures(300, entrance=1)])
    searches = "\n".join([measures(250, entrance=0), measures(250, entrance=1)])

    assert times_to_target(reference, searches, seconds_per_search=1) == {"11": 2}


def test_a_target_never_reached_has_no_time():
    assert times_to_target(measures(200), measures(201, 202), seconds_per_search=1) == {"11": None}


def test_an_entrance_without_any_route_in_the_reference_is_reached_by_any_route():
    assert times_to_target(measures(NO_ROUTE), measures(800, NO_ROUTE), seconds_per_search=1) == {"11": 2}


def test_searches_from_an_entrance_that_the_reference_does_not_know_are_refused():
    with pytest.raises(ValueError, match="reference"):
        times_to_target(measures(200), measures(200, entrance=1), seconds_per_search=1)


def test_the_table_compares_the_searches_on_the_levels_that_all_of_them_reach():
    table = describe({"before": {"11": 4.0, "12": None}, "after": {"11": 1.0, "12": 2.0}})

    assert "| 11 | 4.0 s | 1.0 s |" in table
    assert "| 12 | never | 2.0 s |" in table
    assert "after: 4.0 times as quick as before on the levels that both reach" in table
