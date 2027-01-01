from pathlib import Path

import pytest
from play import RUNS
from play_in_flash import (
    FlashStopped,
    PlayedOtherwise,
    check_same_dice,
    dice_after_each_tick,
    flash_plays_it_like_ruffle,
    orders_of,
    play_to_the_end,
)
from run import read_run
from ticks import Tick

DICE_OF_RUFFLE = [7, 7, 31, 45, 12]


def pictures_with(dice):
    return [{"dice": face} for face in dice]


def test_flash_plays_like_ruffle_the_runs_whose_frames_last_as_usual():
    played_otherwise = {name for name, kept in RUNS.items() if not flash_plays_it_like_ruffle(read_run(kept.route))}

    assert played_otherwise == {"order_82.1", "order_82.3"}


def test_each_order_tells_how_long_the_frame_lasts_and_the_keys_held():
    orders = orders_of([Tick("LU"), Tick("", milliseconds=499)])

    assert orders == "25 ff51 ff52\n499\n"


def test_a_photograph_is_ordered_with_its_frame():
    two_frames_at_once = Tick("C", milliseconds=499, frames_of_the_game=2)

    orders = orders_of([Tick("L"), two_frames_at_once, Tick("")], photographs={3: Path("/tmp/3.png")})

    assert orders == "25 ff51\n499 63 /tmp/3.png\n25\n"


def test_the_frames_that_ruffle_plays_at_once_are_one_frame_in_flash():
    just_before_the_run = 1
    pictures = pictures_with([just_before_the_run, 10, 20, 30, 40])

    dice = dice_after_each_tick([Tick("L"), Tick("C", milliseconds=499, frames_of_the_game=2), Tick("R")], pictures)

    assert dice == {1: 10, 3: 30, 4: 40}


def test_the_same_dice_at_each_frame_are_the_same_run():
    assert check_same_dice(dict(enumerate(DICE_OF_RUFFLE, 1)), DICE_OF_RUFFLE) == []


def test_dice_rolled_one_frame_later_do_not_change_the_run():
    rolled_late = [7, 7, 30, 45, 12]

    assert check_same_dice(dict(enumerate(DICE_OF_RUFFLE, 1)), rolled_late) == [3]


def test_dice_that_stay_different_are_another_run():
    other_dice = [7, 8, 31, 46, 13]

    with pytest.raises(PlayedOtherwise, match="from frame 4 on"):
        check_same_dice(dict(enumerate(DICE_OF_RUFFLE, 1)), other_dice)


def test_a_last_frame_with_other_dice_is_not_forgiven():
    with pytest.raises(PlayedOtherwise, match="from frame 5 on"):
        check_same_dice(dict(enumerate(DICE_OF_RUFFLE, 1)), [7, 7, 31, 45, 99])


@pytest.mark.parametrize("frames", [0, 4])
def test_a_game_that_stops_before_the_end_says_nothing_of_the_run(frames):
    with pytest.raises(FlashStopped, match=f"{frames} frames out of 5"):
        check_same_dice(dict(enumerate(DICE_OF_RUFFLE, 1)), DICE_OF_RUFFLE[:frames])


def test_a_player_that_fails_tells_why(tmp_path):
    fails = ["sh", "-c", "echo no screen >&2; exit 1"]

    with pytest.raises(FlashStopped, match="no screen"):
        play_to_the_end(fails, environment={}, log=tmp_path / "log", seconds=10)


def test_a_player_that_never_ends_is_stopped(tmp_path):
    with pytest.raises(FlashStopped, match="did not play the run to its end"):
        play_to_the_end(["sleep", "30"], environment={}, log=tmp_path / "log", seconds=0.1)
