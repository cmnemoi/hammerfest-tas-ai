import configparser
import tarfile
from dataclasses import replace

import pytest
from libtas_movie import (
    FRAMES_BEFORE_THE_CLICK,
    FRAMES_BEFORE_THE_KEYS,
    FRAMES_PER_SECOND,
    ROUTES,
    clock_at_the_launch,
    frames_of,
    movie_of,
    write_movie,
)
from real_game import Hold
from run import LevelRoute, Run, read_run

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


def test_libtas_presses_the_key_that_shows_the_numbers_of_the_enemies():
    run = replace(RUN, levels=(LevelRoute(level=0, entrance="", holds=(Hold("X", 1),), wait=0),))

    assert frames_of(run)[-1].startswith("|K78|")


def test_libtas_presses_the_keys_that_talk_to_someone_and_open_a_shortcut():
    run = replace(RUN, levels=(LevelRoute(level=0, entrance="", holds=(Hold("E", 1), Hold("KT", 1)), wait=0),))

    assert [frame.split("|M")[0] for frame in frames_of(run)[-2:]] == ["|Kff0d", "|K6b:74"]


def test_the_mouse_clicks_once_on_play():
    clicks = [number for number, frame in enumerate(frames_of(RUN)) if "A:1...." in frame]

    assert clicks == [FRAMES_BEFORE_THE_KEYS - 2]


def files_of(movie):
    with tarfile.open(movie) as archive:
        return {name: archive.extractfile(name).read().decode() for name in archive.getnames()}


@pytest.fixture
def movie(tmp_path):
    write_movie(RUN, tmp_path / "run.ltm")
    return files_of(tmp_path / "run.ltm")


def test_libtas_finds_every_frame_and_the_clock_in_the_movie(movie):
    settings = configparser.ConfigParser()
    settings.read_string(movie["config.ini"])

    assert settings["General"]["frame_count"] == str(len(movie["inputs"].splitlines()))
    assert settings["General"]["initial_time_sec"] == "1791142418"
    assert settings["General"]["initial_time_nsec"] == "901000000"
    assert settings["General"]["framerate_num"] == "40"
    assert settings["General"]["variable_framerate"] == "false"


RUN_WITH_A_LONG_FRAME = replace(
    RUN,
    levels=(LevelRoute(0, "", (Hold("C", 1), Hold("", 1, milliseconds=500), Hold("", 4, milliseconds=0)), wait=1),),
)


def test_each_frame_says_how_long_it_lasts_when_one_of_them_is_long():
    menu = frames_of(RUN_WITH_A_LONG_FRAME)[:FRAMES_BEFORE_THE_KEYS]
    keys = frames_of(RUN_WITH_A_LONG_FRAME)[FRAMES_BEFORE_THE_KEYS:]

    assert {frame.split("T")[-1] for frame in menu} == {"1000:25|"}
    assert keys == [
        "|K63|M210:260:A:.....:0|T1000:25|",
        "|M210:260:A:.....:0|T1000:500|",
        "|M210:260:A:.....:0|T1000:25|",
    ]


def test_libtas_reads_the_time_of_each_frame_only_when_it_varies(tmp_path):
    write_movie(RUN_WITH_A_LONG_FRAME, tmp_path / "long.ltm")
    settings = configparser.ConfigParser()
    settings.read_string(files_of(tmp_path / "long.ltm")["config.ini"])

    assert settings["General"]["variable_framerate"] == "true"


def test_the_clock_wakes_up_ruffle_but_never_advances_because_the_computer_is_busy(movie):
    """Never advancing is -1, and Ruffle could freeze. The box of libTAS writes 100, which a busy computer reaches."""
    settings = configparser.ConfigParser()
    settings.read_string(movie["config.ini"])

    assert int(settings["mainthread_timetrack"]["clock_gettime_monotonic"]) >= 2000


def test_the_downloads_have_15_seconds_to_end_before_the_click():
    assert FRAMES_BEFORE_THE_CLICK == 15 * FRAMES_PER_SECOND


def test_the_movie_holds_the_frames_of_the_run(movie):
    assert movie["inputs"].splitlines() == frames_of(RUN)


@pytest.mark.parametrize("route", ROUTES, ids=lambda route: route.stem)
def test_the_movie_in_the_repository_is_the_one_of_the_current_route(route, tmp_path):
    """To write it again: python tas/libtas_movie.py"""
    write_movie(read_run(route), tmp_path / "run.ltm")

    assert files_of(movie_of(route)) == files_of(tmp_path / "run.ltm")


def test_each_run_has_its_movie():
    assert [movie_of(route).name for route in ROUTES] == [
        "route.ltm",
        "route_rng.ltm",
        "route_any.ltm",
        "order_15.11.1.ltm",
        "order_82.1.ltm",
        "order_82.2.ltm",
        "order_82.3.ltm",
        "order_54.6.ltm",
        "order_54.12.1G.8.ltm",
        "cenotaphe_de_byakuren.ltm",
        "grotte_des_heros.ltm",
    ]


def test_the_same_run_always_gives_the_same_file(tmp_path):
    write_movie(RUN, tmp_path / "one.ltm")
    write_movie(RUN, tmp_path / "other.ltm")

    assert (tmp_path / "one.ltm").read_bytes() == (tmp_path / "other.ltm").read_bytes()
