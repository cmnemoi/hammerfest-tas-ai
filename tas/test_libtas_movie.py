import configparser
import tarfile

import pytest
from libtas_movie import (
    FRAMES_BEFORE_THE_CLICK,
    FRAMES_BEFORE_THE_KEYS,
    FRAMES_PER_SECOND,
    clock_at_the_launch,
    frames_of,
    write_movie,
)
from real_game import Hold
from run import LevelRoute, Run

SECOND = 1_000_000
RUN = Run(
    options=("boost",),
    time_of_the_first_roll=1791142419 * SECOND + 1000,
    levels=(LevelRoute(level=0, entrance="", holds=(Hold("", 1), Hold("LS", 2)), wait=1),),
)


def test_the_clock_starts_early_enough_to_give_the_seed_after_the_loading():
    assert clock_at_the_launch(RUN) == 1791142418 * SECOND + 901_000


def test_the_keys_of_the_run_come_after_the_menu():
    frames = frames_of(RUN)

    assert [frame.split("|M")[0] for frame in frames[FRAMES_BEFORE_THE_KEYS:]] == ["", "|Kff51:20", "|Kff51:20", ""]


def test_the_mouse_clicks_once_on_play():
    clicks = [number for number, frame in enumerate(frames_of(RUN)) if "A:1...." in frame]

    assert clicks == [FRAMES_BEFORE_THE_KEYS - 2]


@pytest.fixture
def movie(tmp_path):
    write_movie(RUN, tmp_path / "run.ltm")
    with tarfile.open(tmp_path / "run.ltm") as archive:
        yield {name: archive.extractfile(name).read().decode() for name in archive.getnames()}


def test_libtas_finds_every_frame_and_the_clock_in_the_movie(movie):
    settings = configparser.ConfigParser()
    settings.read_string(movie["config.ini"])

    assert settings["General"]["frame_count"] == str(len(movie["inputs"].splitlines()))
    assert settings["General"]["initial_time_sec"] == "1791142418"
    assert settings["General"]["initial_time_nsec"] == "901000000"
    assert settings["General"]["framerate_num"] == "40"


def test_the_box_of_the_monotonic_clock_is_ticked_or_ruffle_could_freeze(movie):
    """The box of libTAS writes 100 when it is ticked, and -1 otherwise."""
    settings = configparser.ConfigParser()
    settings.read_string(movie["config.ini"])

    assert settings["mainthread_timetrack"]["clock_gettime_monotonic"] == "100"


def test_the_downloads_have_15_seconds_to_end_before_the_click():
    assert FRAMES_BEFORE_THE_CLICK == 15 * FRAMES_PER_SECOND


def test_the_movie_holds_the_frames_of_the_run(movie):
    assert movie["inputs"].splitlines() == frames_of(RUN)
