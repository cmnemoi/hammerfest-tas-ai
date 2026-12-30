"""The plans of the repository, and the program that checks them."""

import pytest
from check_plans import PLANS, FollowedRoute, check_plan, compare, look_at_level
from plan import WhatHappens, read_plan
from test_plan import GOOD_PLAN


@pytest.fixture
def plans(tmp_path):
    def write(name, text):
        file = tmp_path / name
        file.write_text(text)
        return file

    return write


def test_a_level_tells_its_enemies_and_the_bombs_of_its_rays():
    level = look_at_level(12)

    assert (level.enemies, set(level.bombs)) == (3, {"classic", "blue"})


def test_a_good_plan_passes(plans):
    assert check_plan(plans("012.toml", GOOD_PLAN)) == []


def test_the_name_of_the_file_is_the_number_of_the_level(plans):
    assert check_plan(plans("013.toml", GOOD_PLAN)) == ["the plan of level 12 must be in 012.toml"]


def test_an_unreadable_plan_is_a_mistake(plans):
    assert check_plan(plans("012.toml", 'level = "12"')) == ["idea is missing"]


def test_a_level_that_does_not_exist_is_a_mistake(plans):
    assert check_plan(plans("912.toml", GOOD_PLAN.replace("level = 12", "level = 912"))) == ["there is no level 912"]


def seen(column, row, *, bombs=0, enemies=3) -> WhatHappens:
    return WhatHappens(column=column, row=row, bomb_kind="classic", bombs=bombs, frozen=0, enemies=enemies)


def test_a_route_is_compared_with_its_plan_step_by_step():
    waiting = [seen(0, 0)] * 89
    route = FollowedRoute([*waiting, seen(14, 5, bombs=1), seen(8, 27, enemies=0)], outcome="left")

    assert compare(read_plan(GOOD_PLAN), route) == [
        "first bomb: frame 90, 6 frames late",
        "way out: frame 91, 195 frames early",
    ]


def test_a_step_that_the_route_does_otherwise_is_told():
    route = FollowedRoute([seen(0, 0)], outcome="left")

    assert compare(read_plan(GOOD_PLAN), route) == ["first bomb: done otherwise", "way out: done otherwise"]


@pytest.mark.parametrize("file", sorted(PLANS.glob("*.toml")), ids=lambda file: file.name)
def test_the_plans_of_the_repository_have_no_mistake(file):
    assert check_plan(file) == []
