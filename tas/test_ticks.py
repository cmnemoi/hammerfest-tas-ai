"""The frames that Ruffle plays at once when it is late."""

import pytest
from real_game import Hold
from ticks import Tick, UnplayableFrames, ticks_of


def test_usual_frames_last_25_ms_each():
    assert ticks_of([Hold("L", 2), Hold("", 1)]) == [Tick("L", 25), Tick("L", 25), Tick("", 25)]


@pytest.mark.parametrize("milliseconds", [160, 499, 500])
def test_a_long_frame_is_played_with_the_four_next_ones(milliseconds):
    holds = [Hold("", 1), Hold("C", 1, milliseconds), Hold("C", 4, milliseconds=0), Hold("", 1)]

    assert ticks_of(holds) == [Tick("", 25), Tick("C", milliseconds, frames_of_the_game=5), Tick("", 25)]


@pytest.mark.parametrize(
    "holds",
    [
        [Hold("", 1, milliseconds=0)],
        [Hold("", 1, milliseconds=500)],
        [Hold("", 1, milliseconds=500), Hold("", 5, milliseconds=0)],
        [Hold("", 1, milliseconds=500), Hold("L", 4, milliseconds=0)],
        [Hold("", 1, milliseconds=20)],
    ],
    ids=["nothing before", "alone", "too many at once", "other keys", "too short"],
)
def test_ruffle_cannot_play_some_frames(holds):
    with pytest.raises(UnplayableFrames):
        ticks_of([*holds, Hold("", 10)])
