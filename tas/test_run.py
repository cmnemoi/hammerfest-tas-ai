import pytest
from real_game import Hold
from run import (
    BrokenRun,
    LevelRoute,
    Run,
    check_run,
    first_frames,
    frames_until_the_last_exit,
    keys_of,
    read_run,
    write_run,
)

LEVEL_0 = LevelRoute(level=0, entrance="", holds=(Hold("", 2), Hold("R", 1)), wait=2)
LEVEL_10 = LevelRoute(level=10, entrance="level 10 igor 20.0 …", holds=(Hold("LU", 2),), wait=1)
LEVELS = (LEVEL_0, LEVEL_10)
RUN = Run(options=("boost", "noeffect"), time_of_the_first_roll=1791142419001000, levels=LEVELS)


def igor_in(level, x=20.0):
    return {"level": float(level), "igor_x": x}


GOOD_PICTURES = [igor_in(0), igor_in(0), igor_in(10), igor_in(10), igor_in(10), igor_in(10), igor_in(11), igor_in(11)]


def test_a_run_is_the_same_once_written_and_read(tmp_path):
    write_run(RUN, tmp_path / "route.json")

    assert read_run(tmp_path / "route.json") == RUN


def test_a_run_that_changes_the_time_of_the_frames_is_the_same_once_written_and_read(tmp_path):
    level = LevelRoute(
        level=0, entrance="", holds=(Hold("U", 1, milliseconds=499), Hold("", 4, milliseconds=0)), wait=2
    )
    run = Run(options=(), time_of_the_first_roll=1, levels=(level,))

    write_run(run, tmp_path / "route.json")

    assert read_run(tmp_path / "route.json") == run


def test_the_keys_of_include_the_waits_between_the_levels():
    assert keys_of(LEVELS) == [Hold("", 2), Hold("R", 1), Hold("", 2), Hold("LU", 2), Hold("", 1)]


def test_a_run_that_leaves_each_level_on_time_is_good():
    check_run(LEVELS, GOOD_PICTURES)


@pytest.mark.parametrize(("frame", "level"), [(1, 10), (2, 0), (5, 11), (6, 10)])
def test_leaving_a_level_too_early_or_too_late_breaks_the_run(frame, level):
    pictures = list(GOOD_PICTURES)
    pictures[frame] = igor_in(level)

    with pytest.raises(BrokenRun, match="does not leave"):
        check_run(LEVELS, pictures)


def test_arriving_in_another_level_breaks_the_run():
    pictures = [*GOOD_PICTURES[:2], *[igor_in(1)] * 6]

    with pytest.raises(BrokenRun, match="level 0 leads to level 1, not to level 10"):
        check_run(LEVELS, pictures)


def test_a_broken_run_tells_the_first_level_that_goes_wrong():
    with pytest.raises(BrokenRun) as broken:
        check_run(LEVELS, [*GOOD_PICTURES[:5], *[igor_in(10)] * 3])

    assert broken.value.place == 1


def test_entering_a_level_elsewhere_than_where_igor_left_breaks_the_run():
    pictures = [*GOOD_PICTURES[:6], igor_in(11, x=20.0), igor_in(11, x=70.0)]

    with pytest.raises(BrokenRun, match="Igor left level 10 at 20.0 and entered level 11 at 70.0"):
        check_run(LEVELS, pictures)


def test_the_warp_to_level_10_moves_igor():
    pictures = (
        [igor_in(0, x=300.0)] * 2 + [igor_in(10, x=300.0)] + [igor_in(10, x=70.0)] * 3 + [igor_in(11, x=70.0)] * 2
    )

    check_run(LEVELS, pictures)


@pytest.mark.parametrize(
    ("frames", "first_ones"),
    [(1, [Hold("L", 1)]), (2, [Hold("L", 2)]), (3, [Hold("L", 2), Hold("R", 1)]), (9, [Hold("L", 2), Hold("R", 3)])],
)
def test_the_first_frames_of_some_holds(frames, first_ones):
    assert first_frames([Hold("L", 2), Hold("R", 3)], frames) == first_ones


def test_the_first_frames_last_as_long_as_the_others():
    assert first_frames([Hold("L", 3, milliseconds=0)], 2) == [Hold("L", 2, milliseconds=0)]


def test_the_run_goes_through_the_cave_of_nausea():
    level_97 = LevelRoute(level=97, entrance="", holds=(Hold("L", 2),), wait=1)
    cave = LevelRoute(level="97.0", entrance="", holds=(Hold("R", 2),), wait=1)
    taken = {"level_behind_the_portal": 126.0, "dimension_behind_the_portal": 1.0}
    in_the_cave = igor_in(126) | {"dimension": 1.0}
    out = {"level_behind_the_portal": 99.0, "dimension_behind_the_portal": 0.0}
    pictures = [igor_in(97), igor_in(97) | taken, in_the_cave, in_the_cave, in_the_cave | out, igor_in(99)]

    check_run([level_97, cave], pictures)


def test_the_run_ends_when_igor_takes_the_elevator_of_the_last_level():
    level_103 = LevelRoute(level=103, entrance="", holds=(Hold("L", 3),), wait=0)
    pictures = [igor_in(103), igor_in(103), igor_in(103) | {"cycles_before_the_credits": 448.0}]

    check_run([level_103], pictures)


def test_tuberculoz_opens_a_door_that_moves_igor():
    level_101 = LevelRoute(level=101, entrance="", holds=(Hold("L", 2),), wait=1)
    pictures = [igor_in(101, x=110.0), igor_in(102, x=110.0), igor_in(102, x=250.0)]

    check_run([level_101], pictures)


@pytest.mark.parametrize("way_out", ["umbrella", "portal"])
def test_umbrellas_and_portals_move_igor(way_out):
    by_umbrella = LevelRoute(level=10, entrance=f"level 10 … leaves_by {way_out}", holds=(Hold("L", 2),), wait=1)
    level_13 = LevelRoute(level=13, entrance="", holds=(Hold("L", 1),), wait=0)
    pictures = [igor_in(10, x=110.0), igor_in(13, x=110.0), igor_in(13, x=250.0), igor_in(14, x=250.0)]

    check_run([by_umbrella, level_13], pictures)


def test_the_goal_of_a_run_is_its_last_exit():
    levels = [LevelRoute(102, "", (Hold("R", 10),), wait=66), LevelRoute(103, "", (Hold("L", 20),), wait=540)]

    assert frames_until_the_last_exit(levels) == 96
