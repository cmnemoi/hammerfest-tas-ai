"""The table of the sizes of Igor that the fast game reads."""

from measure_igor import Pictures, describe, sizes_of
from real_game import Picture

FALLING = 3
RUNNING = 16


def seen(gesture: int, number: int, width: float) -> Picture:
    return {"gesture": float(gesture), "number": float(number), "width": width, "height": 40.0}


def test_a_picture_has_one_size_per_new_frame_spent_on_it():
    a_loop = [seen(RUNNING, 1, 35.0), seen(RUNNING, 2, 36.0), seen(RUNNING, 2, 37.0), seen(RUNNING, 1, 35.0)]

    assert sizes_of(RUNNING, [a_loop]) == {1: [(35.0, 40.0)], 2: [(36.0, 40.0), (37.0, 40.0)]}


def test_only_the_asked_gesture_is_measured():
    assert sizes_of(FALLING, [[seen(RUNNING, 1, 35.0), seen(FALLING, 1, 29.0)]]) == {1: [(29.0, 40.0)]}


def test_the_longest_scene_shows_the_most_sizes():
    short, long = [seen(FALLING, 1, 29.0)], [seen(FALLING, 1, 29.0), seen(FALLING, 1, 28.0)]

    assert sizes_of(FALLING, [short, long]) == {1: [(29.0, 40.0), (28.0, 40.0)]}


def test_the_table_is_written_in_rust():
    falling = {1: [(29.1, 42.65)], 2: [(28.5, 43.15)]}
    running = {1: [(36.0, 42.0), (37.0, 41.0)] * 2}

    table = describe({7: Pictures({"falling": falling}, running)})

    assert "pub const WITH_HEAD_7: Pictures = Pictures {\n    falling: &[(29.1, 42.65), (28.5, 43.15)]," in table
    assert "    running: [\n        &[(36.0, 42.0), (37.0, 41.0)],\n    ],\n};" in table
