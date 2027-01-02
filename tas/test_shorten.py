from dataclasses import replace
from pathlib import Path

import pytest
from entrance import NeverEntered
from order import OrderMissed
from real_game import Hold
from run import BrokenRun, LevelRoute, Run
from shorten import (
    ConfirmedRun,
    Effort,
    Shortcut,
    command_of_the_search,
    described_to_the_fast_game,
    keep_what_works,
    read_shortcuts,
    with_its_entrances,
    with_shortcuts,
    written_shortcuts,
)
from test_convert_inputs import Corridor

RUN = Run(
    options=("noeffect",),
    time_of_the_first_roll=0,
    levels=tuple(LevelRoute(level, f"level {level}", (Hold("R", 10),), wait=66) for level in range(10, 14)),
)


def shortcut(place):
    return Shortcut(place, (Hold("R", 9),))


def the_real_game_that_refuses(*places):
    """It refuses a run where one of these levels has changed."""

    def confirm(run):
        if any(run.levels[place].frames < RUN.levels[place].frames for place in places):
            raise OrderMissed
        return ConfirmedRun(run, frames_until_the_goal=0, text="")

    return confirm


def levels_changed(run):
    return [place for place, route in enumerate(run.levels) if route != RUN.levels[place]]


def test_a_shortcut_only_changes_the_keys_of_its_level():
    shorter = with_shortcuts(RUN, [shortcut(1)])

    assert levels_changed(shorter) == [1]
    assert shorter.levels[1] == replace(RUN.levels[1], holds=(Hold("R", 9),))


def test_every_shortcut_is_kept_when_the_real_game_accepts_them_all():
    confirmed = keep_what_works(RUN, [shortcut(0), shortcut(2)], the_real_game_that_refuses())

    assert levels_changed(confirmed.run) == [0, 2]


@pytest.mark.parametrize("refused", range(4))
def test_a_refused_shortcut_does_not_prevent_the_others(refused):
    confirmed = keep_what_works(RUN, [shortcut(place) for place in range(4)], the_real_game_that_refuses(refused))

    assert levels_changed(confirmed.run) == [place for place in range(4) if place != refused]


@pytest.mark.parametrize("bad", range(3))
def test_the_last_shortcut_before_the_place_where_the_run_breaks_is_given_up(bad):
    runs_played = []

    def confirm(run):
        runs_played.append(run)
        if bad in levels_changed(run):
            raise BrokenRun("it goes wrong a little later", place=bad + 1 if bad == 2 else bad)
        return ConfirmedRun(run, frames_until_the_goal=0, text="")

    confirmed = keep_what_works(RUN, [shortcut(place) for place in range(3)], confirm)

    assert levels_changed(confirmed.run) == [place for place in range(3) if place != bad]
    assert len(runs_played) == 2


def test_another_shortcut_of_the_same_level_replaces_a_refused_one():
    quickest, next_quickest = Shortcut(1, (Hold("R", 7),)), Shortcut(1, (Hold("R", 8),))
    found = [quickest, next_quickest]

    def confirm(run):
        if run.levels[1].holds == quickest.holds:
            raise BrokenRun("a bullet hits Igor", place=1)
        return ConfirmedRun(run, frames_until_the_goal=0, text="")

    def quickest_without(refused):
        return [shortcut for shortcut in found if shortcut not in refused][:1]

    confirmed = keep_what_works(RUN, [quickest], confirm, choose_without=quickest_without)

    assert confirmed.run.levels[1].holds == next_quickest.holds


def test_a_refused_shortcut_is_never_tried_again():
    def confirm(run):
        raise BrokenRun("a bullet hits Igor", place=1)

    assert keep_what_works(RUN, [shortcut(1)], confirm, choose_without=lambda refused: [shortcut(1)]) is None


def test_the_run_stays_as_it_was_when_the_real_game_refuses_everything():
    assert keep_what_works(RUN, [shortcut(0)], the_real_game_that_refuses(0)) is None


def test_the_fast_game_receives_three_lines_per_level():
    described = described_to_the_fast_game(replace(RUN, levels=RUN.levels[:1]), lambda level: Path(f"{level}.lvl"))

    assert described == "10.lvl\nlevel 10\nR*10\n"


@pytest.mark.parametrize(
    "unknown",
    [
        LevelRoute(10, "", (Hold("R", 10),), wait=66),
        LevelRoute(10, "level 10", (Hold("C", 2),), wait=66),
        LevelRoute(10, "level 10", (Hold("R", 10, milliseconds=499),), wait=66),
    ],
)
def test_the_lines_are_empty_when_the_fast_game_cannot_play_the_level(unknown):
    described = described_to_the_fast_game(replace(RUN, levels=(unknown,)), lambda level: Path(f"{level}.lvl"))

    assert described == "\n\n\n"


def test_the_shortcuts_are_read_from_the_answer_of_the_fast_game():
    assert read_shortcuts("2 5 R*3 -*2\n") == [Shortcut(2, (Hold("R", 3), Hold("", 2)))]


def test_the_shortcuts_written_for_another_machine_are_read_again():
    found = [Shortcut(2, (Hold("R", 3), Hold("", 2))), Shortcut(5, (Hold("LU", 1),))]

    assert read_shortcuts(written_shortcuts(found)) == found


def test_the_search_starts_from_the_shortcuts_of_the_other_machines():
    effort = Effort(passes=0, searches=4, changes_in_a_search=100, seed=7)

    command = command_of_the_search(effort, known=[Path("one.txt"), Path("other.txt")], ends_with_a_crystal=True)

    assert command[1:] == ["0", "4", "100", "7", "crystal", "one.txt", "other.txt"]


CORRIDORS = Run(
    options=("noeffect",),
    time_of_the_first_roll=0,
    levels=tuple(LevelRoute(level, "", (Hold("R", 3),), wait=3) for level in (10, 11, 12)),
)


def pictures_of(run):
    corridor = Corridor()
    holds = [hold for route in run.levels for hold in (*route.holds, Hold("", route.wait))]
    return corridor.play(corridor.beginning, holds).pictures


def describe(entrance):
    return f"level {entrance.level} at frame {entrance.just_before_the_level['frame']}"


def test_the_pictures_of_the_real_game_tell_the_entrance_of_each_level():
    run = with_its_entrances(CORRIDORS, pictures_of(CORRIDORS), describe)

    assert [route.entrance for route in run.levels] == ["", "level 11 at frame 6", "level 12 at frame 12"]


def test_a_run_that_enters_a_level_at_another_frame_is_broken():
    late = replace(CORRIDORS, levels=(replace(CORRIDORS.levels[0], wait=2), *CORRIDORS.levels[1:]))

    with pytest.raises((BrokenRun, NeverEntered)):
        with_its_entrances(late, pictures_of(CORRIDORS), describe)
