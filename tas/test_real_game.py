import sys
from pathlib import Path

import pytest
from real_game import Continuation, Hold, RealGame

FAKE_SIMULATOR = [sys.executable, str(Path(__file__).parent / "fake_simulator.py")]


@pytest.fixture
def game():
    with RealGame(Path(), simulator=FAKE_SIMULATOR, watched={"level": "level", "x": "x", "is_dead": "is_dead"}) as game:
        yield game


def places(pictures):
    return [picture["x"] for picture in pictures]


def test_the_game_shows_what_is_watched_from_its_beginning(game):
    picture = game.beginning.picture

    assert (picture["level"], picture["x"], picture["is_dead"]) == (0, 100, False)


def test_every_picture_carries_the_frame_and_the_state_of_the_dice(game):
    assert (game.beginning.picture["frame"], game.beginning.picture["dice"]) == (0, 1000)


def test_what_does_not_exist_yet_is_absent():
    with RealGame(Path(), simulator=FAKE_SIMULATOR, watched={"bomb": "no_such_thing"}) as game:
        assert game.beginning.picture["bomb"] is None


def test_holding_keys_gives_one_picture_per_frame(game):
    played = game.play(game.beginning, [Hold("R", frames=2), Hold("", frames=1), Hold("L", frames=1)])

    assert places(played.pictures) == [105, 110, 110, 105]


def test_the_same_moment_can_be_continued_several_ways(game):
    to_the_left, to_the_right = game.play_all(
        [Continuation(game.beginning, [Hold("L", frames=1)]), Continuation(game.beginning, [Hold("R", frames=3)])]
    )

    assert places(to_the_left.pictures) == [95]
    assert places(to_the_right.pictures) == [105, 110, 115]


def test_the_game_goes_on_from_where_a_continuation_ended(game):
    walked = game.play(game.beginning, [Hold("R", frames=2)])

    assert places(game.play(walked.end, [Hold("R", frames=1)]).pictures) == [115]


def clocks(pictures):
    return [picture["clock"] for picture in pictures]


def test_the_clock_advances_as_the_game_asks():
    with RealGame(Path(), simulator=FAKE_SIMULATOR, watched={"clock": "clock"}) as game:
        assert clocks(game.play(game.beginning, [Hold("", 2)]).pictures) == [25, 50]


def test_a_hold_can_change_how_long_its_frames_last():
    with RealGame(Path(), simulator=FAKE_SIMULATOR, watched={"clock": "clock"}) as game:
        played = game.play(game.beginning, [Hold("L", 1), Hold("", 2, milliseconds=0), Hold("R", 1, milliseconds=499)])

    assert clocks(played.pictures) == [25, 25, 25, 524]


def test_more_continuations_than_can_run_at_once_keep_their_order(game):
    played = game.play_all([Continuation(game.beginning, [Hold("R", frames=n)]) for n in range(1, 40)])

    assert [each.end.picture["x"] for each in played] == [100 + 5 * n for n in range(1, 40)]


def test_playing_nothing_stays_at_the_same_moment(game):
    played = game.play(game.beginning, [])

    assert (played.pictures, played.end.picture["x"]) == ([], 100)


def test_calling_a_method_of_the_game_changes_it_without_playing_a_frame(game):
    moment = game.call(game.beginning, "goto", 13)

    assert (moment.picture["level"], moment.picture["frame"]) == (13, 0)


def test_a_game_that_plays_for_good_is_photographed_on_its_way(game, tmp_path):
    photographs = {1: tmp_path / "first.png", 3: tmp_path / "third.png"}

    played = game.play_for_good([Hold("R", frames=2), Hold("L", frames=2)], photographs)

    assert places(played.pictures) == [105, 110, 105, 100]
    assert [photograph.read_text() for photograph in photographs.values()] == ["105", "105"]


def test_a_game_that_played_for_good_goes_on_from_its_end(game):
    played = game.play_for_good([Hold("R", frames=2)])

    assert places(game.play(played.end, [Hold("R", frames=1)]).pictures) == [115]
