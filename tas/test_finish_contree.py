"""What each level of a superplay is given: several hunts at once, and a trace of what the real game refuses."""

import pytest
from chain import Arrival
from finish_contree import Hunts, played_from_the_menu
from real_game import Hold
from run import LevelRoute, Run
from superplays import SUPERPLAYS

GROTTE = SUPERPLAYS["grotte_des_heros"]
ENTRANCE = "level grotte-3 …"


@pytest.fixture
def told(tmp_path):
    return tmp_path / "told"


@pytest.fixture
def hunts_of(tmp_path, told):
    """A fast game that finds a way out as long as its seed when it wants to be quick, unless it finds nothing."""

    def hunts(*, finds_quick_ways=True, **effort):
        program = tmp_path / "finish_level"
        when_it_wants_to_be_quick = 'echo "0 $4 L*$4"' if finds_quick_ways else ":"
        program.write_text(f"""#!/bin/sh
echo "$@" >> {told}
entrance=$(cat)
[ "$entrance" = "{ENTRANCE}" ] || exit 1
case "$*" in
  *--quickest*) for flag; do case $flag in --*) shift;; esac; done; {when_it_wants_to_be_quick};;
  *) echo "0 90 R*90";;
esac
""")
        program.chmod(0o755)
        return Hunts(GROTTE, **{"passes": 2, "at_once": 3, "first_seed": 5} | effort, traces=tmp_path, program=program)

    return hunts


def test_the_quickest_way_of_all_the_hunts_comes_first(hunts_of):
    assert hunts_of()(3, ENTRANCE) == [[Hold("L", 5)], [Hold("L", 6)], [Hold("L", 7)]]


def test_another_attempt_at_a_level_hunts_with_other_seeds(hunts_of):
    hunts = hunts_of()

    hunts(3, ENTRANCE)

    assert hunts(3, ENTRANCE)[0] == [Hold("L", 8)]


def test_hunts_that_find_no_quick_way_insist_until_they_find_one(hunts_of):
    assert hunts_of(finds_quick_ways=False, at_once=1)(3, ENTRANCE) == [[Hold("R", 90)]]


def test_hunts_of_all_styles_run_together_for_about_as_long(hunts_of, told):
    hunts_of(at_once=4, passes=2, first_seed=0)(3, ENTRANCE)

    hunts = [line.split(".lvl ") for line in told.read_text().splitlines()]
    passes_and_explorations = [(*numbers.split()[0:4:3], "--crowds" in flags) for flags, numbers in hunts]
    assert sorted(passes_and_explorations) == [
        ("16", "96", False),
        ("2", "96", True),
        ("2", "96", True),
        ("96", "16", False),
    ]


def test_the_levels_that_need_an_ambush_get_one(hunts_of, told):
    hunts = hunts_of(at_once=1)

    hunts(3, ENTRANCE)
    hunts(12, ENTRANCE)

    assert ["--ambushes" in line for line in told.read_text().splitlines()] == [False, True]


def test_some_hunts_learn_to_leap_far(hunts_of, told):
    hunts_of(at_once=4)(3, ENTRANCE)

    assert sum("--leaps" in line for line in told.read_text().splitlines()) == 1


NEW_RUN = Run(("boost",), time_of_the_first_roll=0, levels=())
FIRST = LevelRoute(0, "level grotte-0 …", (Hold("L", 5),), wait=3)
SECOND = LevelRoute(1, "level grotte-1 …", (Hold("R", 7),), wait=3)


def arrived(level, routes, frames):
    return Arrival(level, entrance="", moment=None, frames=frames, routes=routes)


def test_the_first_level_of_a_new_run_also_holds_the_wait_for_the_game():
    run = played_from_the_menu(NEW_RUN, start=arrived(0, (), 16), end=arrived(2, (FIRST, SECOND), 34))

    assert [route.holds for route in run.levels] == [(Hold("", 16), Hold("L", 5)), (Hold("R", 7),)]


def test_a_run_that_goes_on_already_has_this_wait():
    run = played_from_the_menu(NEW_RUN, start=arrived(1, (FIRST,), 24), end=arrived(2, (FIRST, SECOND), 34))

    assert run.levels == (FIRST, SECOND)


def test_the_hunts_of_each_style_leap_in_turn(hunts_of, told):
    hunts_of(at_once=20, passes=1, first_seed=0)(3, ENTRANCE)

    explorations_of_the_leapers = [
        ("--crowds" in hunt, hunt.split(".lvl ")[1].split()[3])
        for hunt in told.read_text().splitlines()
        if "--leaps" in hunt
    ]
    assert set(explorations_of_the_leapers) == {(True, "96"), (False, "96"), (False, "16")}
