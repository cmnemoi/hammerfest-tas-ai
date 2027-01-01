import subprocess

import pytest
from accelerated_wait import Wait, filters_that_show, in_days, waits_of

HOUR = 3_600_000
DAY = 24 * HOUR


def test_usual_frames_are_not_waits():
    assert waits_of([25, 500, 25]) == []


def test_a_wait_stays_five_seconds_on_the_screen():
    assert waits_of([25, 50 * DAY, 25]) == [Wait(picture=1, added_pictures=199, waited_before=0, waited_after=50 * DAY)]


def test_several_waits_share_the_five_seconds_and_one_counter():
    short, long = waits_of([DAY, 25, 9 * DAY])

    assert (short.added_pictures, long.added_pictures) == (19, 179)
    assert (long.waited_before, long.waited_after) == (DAY, 10 * DAY)


def test_the_counter_rises_then_stays_on_the_whole_wait():
    (wait,) = waits_of([49 * DAY + 19 * HOUR])

    assert wait.counters[0] == "0 jour 7 h"
    assert wait.counters[-40:] == ["49 jours 19 h"] * 40


@pytest.mark.parametrize(
    ("milliseconds", "words"),
    [(0, "0 jour 0 h"), (DAY, "1 jour 0 h"), (2 * DAY - 1, "1 jour 23 h"), (2 * DAY, "2 jours 0 h")],
)
def test_the_hours_are_counted_once_they_are_over(milliseconds, words):
    assert in_days(milliseconds) == words


def test_a_usual_film_is_left_as_it_is(tmp_path):
    assert filters_that_show([], tmp_path) == []


def seconds_of(film, stream):
    asked = ["-select_streams", stream, "-show_entries", "stream=duration", "-of", "csv=p=0"]
    return float(subprocess.run(["ffprobe", "-v", "error", *asked, film], capture_output=True, check=True).stdout)


def test_the_picture_and_the_sound_both_stop_during_the_waits(tmp_path):
    """Two waits of half a second each, in a film of two seconds."""
    waits = [Wait(10, 20, 0, DAY), Wait(40, 20, DAY, 2 * DAY)]
    sources = ["-f", "lavfi", "-i", "testsrc=size=420x520:rate=40:duration=2", "-f", "lavfi", "-i", "sine=duration=2"]
    recorded, film = tmp_path / "recorded.mkv", tmp_path / "film.mp4"
    subprocess.run(["ffmpeg", "-v", "error", *sources, "-c:v", "ffv1", "-c:a", "flac", recorded], check=True)

    shown = filters_that_show(waits, tmp_path)
    subprocess.run(
        ["ffmpeg", "-v", "error", "-i", recorded, *shown, "-c:v", "libx264", "-c:a", "aac", film], check=True
    )

    assert seconds_of(film, "v") == pytest.approx(3, abs=0.03)
    assert seconds_of(film, "a") == pytest.approx(3, abs=0.03)
