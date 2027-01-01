import re

import pytest
from hypothesis import given
from inputs import UnreadableInputs, describe_inputs, read_inputs
from real_game import Hold
from run import LevelRoute, Run
from test_run_properties import RUNS, frame_by_frame

WAY = LevelRoute(level=25, entrance="", holds=(Hold("", 20), Hold("R", 25)), wait=101)
ORDER = LevelRoute(
    level=26, entrance="level 15.11.1 igor…", holds=(Hold("RD", 8), Hold("", 16), Hold("SUR", 8)), wait=80
)
RUN = Run(options=("boost", "noeffect"), time_of_the_first_roll=1791142419001000, levels=(WAY, ORDER))
NOTHING_HAPPENS = ({}, {})


def described(run=RUN, stories=NOTHING_HAPPENS):
    return describe_inputs(run, stories).splitlines()


def keys_of_each_level(run):
    return [(route.level, route.wait, [set(keys) for keys in frame_by_frame(route.holds)]) for route in run.levels]


def test_each_hold_tells_when_it_starts_how_long_it_lasts_and_its_keys():
    assert [line for line in described() if line.startswith("  ")] == [
        "    0    0.00    20  -",
        "   20    0.50    25  Right",
        "    0    0.00     8  Right+Down",
        "    8    0.20    16  -",
        "   24    0.60     8  Right+Jump+Bomb",
    ]


def test_the_key_that_shows_the_numbers_of_the_enemies_is_told_and_read_back():
    run = Run((), 0, (LevelRoute(level=0, entrance="", holds=(Hold("X", 2),), wait=1),))

    text = describe_inputs(run, [{}])

    assert "    0    0.00     2  Insight" in text.splitlines()
    assert read_inputs(text) == run


def test_holding_the_same_keys_twice_is_one_action():
    route = LevelRoute(level=0, entrance="", holds=(Hold("UR", 2), Hold("L", 0), Hold("RU", 3)), wait=1)

    assert "    0    0.00     5  Right+Jump" in described(Run((), 0, (route,)), [{}])


RUN_WITH_LONG_FRAMES = Run(
    options=(),
    time_of_the_first_roll=0,
    levels=(LevelRoute(0, "", (Hold("C", 1), Hold("", 1, milliseconds=499), Hold("", 4, milliseconds=0)), wait=1),),
)


def test_the_frames_that_last_another_time_tell_it():
    assert [line for line in described(RUN_WITH_LONG_FRAMES, [{}]) if line.startswith("  ")] == [
        "    0    0.00     1  Map",
        "    1    0.03     1  -@499ms",
        "    2    0.52     4  -@0ms",
    ]


def test_a_run_with_long_frames_is_the_same_once_read():
    assert read_inputs(describe_inputs(RUN_WITH_LONG_FRAMES, [{}])) == RUN_WITH_LONG_FRAMES


def test_what_happens_stands_beside_the_keys_at_its_own_frame():
    story = {8: ["drops a bomb at (3, 4)"], 13: ["a bomb explodes", "dead: kiwi"]}

    lines = described(stories=({}, story))

    after = lines.index("    8    0.20    16  -                 # drops a bomb at (3, 4)")
    assert lines[after + 1].split() == ["#", "13:", "a", "bomb", "explodes;", "dead:", "kiwi"]
    assert lines[after].index("#") == lines[after + 1].index("#")


def test_what_happens_after_the_last_key_is_told_too():
    assert described(stories=({}, {40: ["earns 40,000 points"]}))[-1].split("# ")[1] == "40: earns 40,000 points"


@given(run=RUNS)
def test_the_text_gives_the_same_keys_at_each_frame(run):
    read = read_inputs(describe_inputs(run, [{0: ["Left 3"]} for _ in run.levels]))

    assert keys_of_each_level(read) == keys_of_each_level(run)
    assert (read.options, read.time_of_the_first_roll) == (run.options, run.time_of_the_first_roll)


def edited(line, new_line):
    text = describe_inputs(RUN, NOTHING_HAPPENS)
    assert line in text
    return text.replace(line, new_line)


@pytest.mark.parametrize("new_line", ["5 left+BOMB", "  999   99.99     5  Bomb+Left  # why not"])
def test_only_the_length_and_the_keys_of_a_line_count(new_line):
    read = read_inputs(edited("    8    0.20    16  -", new_line))

    assert read.levels[1].holds[1] == Hold("LS", 5)


@pytest.mark.parametrize(
    ("new_line", "complaint"),
    [
        ("8 0.20 16 Lefft", "Lefft"),
        ("8 0.20 many Left", "many"),
        ("8 0.20 0 Left", "0 frames"),
        ("8 0.20 -3 Left", "-3"),
        ("Left", "Left"),
        ("level twelve", "level twelve"),
    ],
)
def test_a_line_that_means_nothing_is_told_with_its_number(new_line, complaint):
    text = edited("    8    0.20    16  -", new_line)
    number = text.splitlines().index(new_line) + 1

    with pytest.raises(UnreadableInputs, match=rf"line {number}: .*{re.escape(complaint)}"):
        read_inputs(text)


def test_a_level_of_another_dimension_keeps_its_name():
    cave = LevelRoute(level="97.0", entrance="", holds=(Hold("L", 3),), wait=120)

    assert read_inputs(describe_inputs(Run((), 0, (cave,)), [{}])).levels == (cave,)


def test_keys_need_a_level():
    with pytest.raises(UnreadableInputs, match="line 1: .*level"):
        read_inputs("5 Left")


@pytest.mark.parametrize("missing", ["options:", "first roll:"])
def test_the_game_cannot_start_without_its_options_and_its_clock(missing):
    text = "\n".join(line for line in described() if not line.startswith(missing))

    with pytest.raises(UnreadableInputs, match=missing):
        read_inputs(text)
