"""The verdict of the bench: a guess stays only if it is quicker overall and loses no level."""

import pytest
from compare_searches import compare, describe

NO_ROUTE = "-"


def measures(**frames_by_level):
    """level_11=[200, "-"] is two searches of level 11, from two entrances."""
    return "\n".join(
        f"{name.removeprefix('level_')} {entrance} 1 {frames}"
        for name, all_frames in frames_by_level.items()
        for entrance, frames in enumerate(all_frames)
    )


def test_a_guess_that_makes_the_median_quicker_and_loses_nothing_is_kept():
    comparison = compare(measures(level_11=[200, 300, 400] * 5), measures(level_11=[190, 280, 400] * 5))

    assert comparison.median_change == -10
    assert comparison.is_kept


def test_a_guess_that_may_be_quicker_by_luck_is_not_kept():
    comparison = compare(measures(level_11=[300] * 5), measures(level_11=[200] * 5))

    assert comparison.chance_of_such_luck == pytest.approx(2 / 2**5)
    assert not comparison.is_kept


def test_the_searches_that_end_the_same_say_nothing_of_the_luck():
    comparison = compare(measures(level_11=[300] * 8), measures(level_11=[200] * 4 + [300] * 3 + [310]))

    assert comparison.chance_of_such_luck == pytest.approx(2 * (1 + 5) / 2**5)


def test_without_any_difference_everything_may_be_luck():
    same = measures(level_11=[200, 300])

    assert compare(same, same).chance_of_such_luck == 1


def test_a_guess_that_changes_nothing_is_not_kept():
    same = measures(level_11=[200, 300])

    assert not compare(same, same).is_kept


def test_a_guess_that_loses_a_level_is_refused_even_if_it_is_quicker_elsewhere():
    before = measures(level_11=[300] * 20, level_12=[NO_ROUTE, 400])
    after = measures(level_11=[200] * 20, level_12=[NO_ROUTE, NO_ROUTE])

    comparison = compare(before, after)

    assert comparison.levels_lost == ["12"]
    assert not comparison.is_kept


def test_a_search_without_any_route_is_worse_than_the_slowest_route():
    comparison = compare(measures(level_11=[800]), measures(level_11=[NO_ROUTE]))

    assert comparison.median_change > 0


def test_a_search_that_never_finds_anything_says_nothing_of_the_median():
    """Two failures are not a tie: there is nothing to compare."""
    before = measures(level_11=[300], level_16=[NO_ROUTE] * 3)
    after = measures(level_11=[250], level_16=[NO_ROUTE] * 3)

    assert compare(before, after).median_change == -50


def test_the_table_shows_the_median_of_each_level_and_how_many_searches_found_a_route():
    before = measures(level_11=[200, 300, 500], level_16=[NO_ROUTE])
    after = measures(level_11=[210, 260, NO_ROUTE], level_16=[NO_ROUTE])

    table = describe(compare(before, after))

    assert "| 11 | 300 (3/3) | 260 (2/3) | -40 |" in table
    assert "| 16 | - (0/1) | - (0/1) |  |" in table
