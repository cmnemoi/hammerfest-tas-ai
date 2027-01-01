import shutil
from dataclasses import replace
from pathlib import Path

import film_with_sound
import numpy as np
import pytest
from film_with_sound import (
    Difference,
    FilmingFailed,
    RecordingCrashed,
    check_that_the_run_went_well,
    chosen_among,
    difference_between,
    environment_of_libtas,
    longest_part,
    longest_recording,
    mp4_without_the_menu,
    pictures_of_the_film,
    play_to_the_end,
    record_despite_a_crash,
    script_of_the_pace,
    seconds_recorded,
    settings_of_libtas,
)
from libtas_movie import FRAMES_BEFORE_THE_CLICK
from PIL import Image, ImageChops
from real_game import Hold
from run import LevelRoute, Run

THREE_SECONDS = 120
FIFTY_DAYS = 50 * 24 * 3600 * 1000
RUN = Run(
    options=("boost",),
    time_of_the_first_roll=1791142419001000,
    levels=(LevelRoute(level=0, entrance="", holds=(Hold("L", THREE_SECONDS - 20),), wait=20),),
)


def test_each_frame_of_the_game_is_a_frame_of_the_film(tmp_path):
    settings_of_libtas(tmp_path, RUN)

    assert "video_framerate=40" in (tmp_path / ".config/libTAS/ruffle.ini").read_text()


def test_libtas_asks_nothing_at_its_first_launch(tmp_path):
    settings_of_libtas(tmp_path, RUN)

    assert "allow_downloads=0" in (tmp_path / ".config/libTAS/libTAS.ini").read_text()


def test_libtas_reads_our_settings_even_when_the_computer_keeps_them_elsewhere(tmp_path, monkeypatch):
    monkeypatch.setenv("XDG_CONFIG_HOME", "/home/runner/.config")

    environment = environment_of_libtas(tmp_path, display=":7")

    settings_of_libtas(tmp_path, RUN)
    assert (Path(environment["XDG_CONFIG_HOME"]) / "libTAS/libTAS.ini").exists()


def test_libtas_lets_the_server_answer_after_the_click_on_play(tmp_path):
    script = script_of_the_pace(tmp_path, frames=700).read_text()

    assert f"frame >= {FRAMES_BEFORE_THE_CLICK}" in script
    assert "runtime.sleepMS" in script


def test_libtas_hurries_once_the_server_has_answered(tmp_path):
    script = script_of_the_pace(tmp_path, frames=700).read_text()

    assert script.index("runtime.sleepMS") < script.index("runtime.setFastForward(1)")


def test_a_game_that_stops_answering_is_an_error_that_tells_what_it_said(tmp_path):
    stuck = ["sh", "-c", "echo no cursor; sleep 60 & sleep 60"]

    with pytest.raises(RecordingCrashed, match="no cursor"):
        play_to_the_end(stuck, {}, log=tmp_path / "log", seconds=1, end_of_the_movie=tmp_path / "end")


def test_a_game_that_crashes_is_an_error_that_tells_what_it_said(tmp_path):
    with pytest.raises(RecordingCrashed, match="no screen"):
        play_to_the_end(
            ["sh", "-c", "echo no screen >&2; exit 1"],
            {},
            log=tmp_path / "log",
            seconds=9,
            end_of_the_movie=tmp_path / "end",
        )


def test_the_recording_is_whole_even_when_libtas_ends_before_the_program_that_writes_it(tmp_path):
    recording = tmp_path / "part.mkv"

    play_to_the_end(
        ["sh", "-c", f"(sleep 0.3; echo whole > {recording}) &"],
        {},
        log=tmp_path / "log",
        seconds=9,
        end_of_the_movie=tmp_path / "end",
    )

    assert recording.read_text() == "whole\n"


def test_a_game_that_does_not_close_after_its_movie_is_stopped(tmp_path, monkeypatch):
    game, end = tmp_path / "game", tmp_path / "end"
    shutil.copy2(shutil.which("sleep"), game)
    monkeypatch.setattr(film_with_sound, "RUFFLE_WITH_A_WINDOW", game)
    monkeypatch.setattr(film_with_sound, "SECONDS_TO_CLOSE", 0.2)

    recording = tmp_path / "part.mkv"
    libtas = f"({game} 60; sleep 0.3; echo whole > {recording}) & touch {end}; exec sleep 60"

    play_to_the_end(["sh", "-c", libtas], {}, log=tmp_path / "log", seconds=9, end_of_the_movie=end)

    assert recording.read_text() == "whole\n"


def test_libtas_tells_when_the_movie_ends(tmp_path):
    script = script_of_the_pace(tmp_path, frames=700).read_text()

    assert "frame >= 700" in script
    assert str(tmp_path / "end-of-the-movie") in script


def test_a_recording_that_is_never_whole_is_an_error(tmp_path):
    with pytest.raises(RecordingCrashed):
        play_to_the_end(
            ["sh", "-c", "sleep 60 &"], {}, log=tmp_path / "log", seconds=0.5, end_of_the_movie=tmp_path / "end"
        )


class Recorder:
    """It fails with each of these errors, then it records. It leaves its files behind, as libTAS does."""

    def __init__(self, *errors):
        self._errors, self.tries = list(errors), 0

    def __call__(self, folder):
        self.tries += 1
        (folder / ".config").mkdir()
        if self._errors:
            raise self._errors.pop(0)
        return folder / "part.mkv"


def test_a_recording_that_goes_well_is_made_once(tmp_path):
    recorder = Recorder()

    record_despite_a_crash(recorder, tmp_path)

    assert recorder.tries == 1


def test_a_recording_that_crashes_starts_again_and_tells_why(tmp_path, capsys):
    recorder = Recorder(RecordingCrashed("corrupted double-linked list"))

    assert record_despite_a_crash(recorder, tmp_path).name == "part.mkv"
    assert "corrupted double-linked list" in capsys.readouterr().err


def test_a_recording_that_crashes_twice_is_an_error(tmp_path):
    recorder = Recorder(RecordingCrashed("first"), RecordingCrashed("second"))

    with pytest.raises(RecordingCrashed, match="second"):
        record_despite_a_crash(recorder, tmp_path)


def test_another_failure_does_not_start_the_recording_again(tmp_path):
    recorder = Recorder(FilmingFailed("libTAS recorded nothing"))

    with pytest.raises(FilmingFailed, match="recorded nothing"):
        record_despite_a_crash(recorder, tmp_path)
    assert recorder.tries == 1


def test_the_film_is_the_part_recorded_once_the_window_has_its_size(tmp_path):
    (tmp_path / "part.mkv").write_bytes(b"short")
    (tmp_path / "part_1.mkv").write_bytes(b"much longer")

    assert longest_part(tmp_path).name == "part_1.mkv"


def test_libtas_that_films_nothing_is_an_error(tmp_path):
    with pytest.raises(FilmingFailed):
        longest_part(tmp_path)


def test_the_film_starts_with_the_run_and_not_with_the_menu(tmp_path):
    command = mp4_without_the_menu(tmp_path / "part.mkv", RUN, tmp_path / "film.mp4")

    assert command[command.index("-sseof") + 1] == "-3.0"
    assert command.index("-sseof") < command.index("-i")


def picture(color, *, block=None):
    drawn = Image.new("RGB", (100, 100), color)
    if block:
        drawn.paste(block, (45, 45, 55, 55))
    return drawn


def test_the_film_is_compared_with_the_real_game_up_to_its_last_frame():
    assert list(chosen_among(pictures_of_the_film(RUN), count=4)) == [30, 59, 88, 118]


def test_each_frame_of_a_usual_run_has_its_picture():
    assert pictures_of_the_film(RUN) == {frame: frame for frame in range(1, THREE_SECONDS - 1)}


def test_a_long_frame_stays_on_many_pictures():
    holds = (Hold("C", 1), Hold("", 1, milliseconds=500), Hold("", 4, milliseconds=0), Hold("", 3))
    run = replace(RUN, levels=(LevelRoute(level=0, entrance="", holds=holds, wait=0),))

    assert pictures_of_the_film(run) == {1: 1, 6: 21, 7: 22}


def waiting_for(*long_frames):
    """Each of them is played with the four next ones."""
    waits = [hold for frame in long_frames for hold in (Hold("", 1, frame), Hold("", 4, milliseconds=0))]
    holds = (Hold("C", 1), *waits, Hold("", 3))
    return replace(RUN, levels=(LevelRoute(level=0, entrance="", holds=holds, wait=0),))


def test_a_wait_of_many_days_is_one_picture_for_libtas_and_five_seconds_of_the_film():
    run = waiting_for(FIFTY_DAYS)

    assert seconds_recorded(run) == 5 * 0.025
    assert pictures_of_the_film(run) == {1: 1, 6: 201, 7: 202}


def test_the_film_says_how_long_the_run_waits(tmp_path):
    usual = mp4_without_the_menu(tmp_path / "part.mkv", RUN, tmp_path / "film.mp4")
    waiting = mp4_without_the_menu(tmp_path / "part.mkv", waiting_for(FIFTY_DAYS), tmp_path / "film.mp4")

    assert "-filter_complex" not in usual
    assert "-filter_complex" in waiting


def test_libtas_records_one_picture_per_frame_when_the_run_waits_for_days(tmp_path):
    settings_of_libtas(tmp_path, waiting_for(FIFTY_DAYS))

    assert "video_framerate=0" in (tmp_path / ".config/libTAS/ruffle.ini").read_text()


def test_the_film_of_a_wait_of_many_days_cannot_show_how_long_the_other_frames_last():
    with pytest.raises(FilmingFailed, match="500 ms"):
        seconds_recorded(waiting_for(FIFTY_DAYS, 500))


BLACK, WHITE = picture("black"), picture("white")


def test_the_compression_of_the_film_is_not_a_difference():
    assert difference_between(picture((100, 100, 100)), picture((110, 105, 100))) == Difference(0, 0)


def test_igor_elsewhere_is_a_difference():
    with_igor = picture("black", block="white")

    assert difference_between(with_igor, BLACK) == Difference(lighter=pytest.approx(0.01), darker=0)
    assert difference_between(BLACK, with_igor) == Difference(lighter=0, darker=pytest.approx(0.01))


def test_a_level_that_scrolls_one_point_lower_is_the_same():
    lines = Image.fromarray(np.repeat(np.arange(100, dtype=np.uint8) % 2 * 255, 100).reshape(100, 100))

    assert difference_between(lines, ImageChops.offset(lines, 0, 1)) == Difference(0, 0)
    assert difference_between(lines.rotate(90), ImageChops.offset(lines.rotate(90), 1, 0)) != Difference(0, 0)


def test_a_film_like_the_real_game_is_kept():
    check_that_the_run_went_well([(25, BLACK, BLACK)])


def test_a_glow_that_the_film_lacks_for_a_moment_is_not_a_run_that_went_wrong():
    check_that_the_run_went_well([(25, BLACK, BLACK), (50, BLACK, WHITE), (75, BLACK, BLACK)])


def test_a_dark_level_where_the_film_always_lacks_the_soft_glow_around_igor_is_kept():
    soft_glow = picture((70, 70, 70))

    check_that_the_run_went_well([(25, BLACK, soft_glow), (50, BLACK, soft_glow), (75, BLACK, soft_glow)])


@pytest.mark.parametrize(
    "pictures",
    [
        pytest.param([(25, BLACK, BLACK), (50, BLACK, WHITE)], id="until the end"),
        pytest.param([(50, BLACK, WHITE), (75, BLACK, WHITE), (100, BLACK, BLACK)], id="twice in a row"),
        pytest.param([(50, WHITE, BLACK), (75, BLACK, BLACK)], id="with something that the game does not show"),
    ],
)
def test_a_film_where_the_run_went_wrong_is_refused(pictures):
    with pytest.raises(FilmingFailed, match="frame 50"):
        check_that_the_run_went_well(pictures)


def test_a_long_run_has_more_time_to_be_recorded():
    assert longest_recording(seconds=600) - longest_recording(seconds=60) == 540 * 4
