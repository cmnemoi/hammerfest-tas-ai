"""The orders given to the real game to film a part of the run."""

from pathlib import Path

from film_run import film_orders, shares
from real_game import Hold

FOLDER = Path("film")


def test_keys_are_pressed_and_released_only_when_they_change():
    orders = film_orders([Hold("LU", 2), Hold("L", 1), Hold("", 1)], range(0), FOLDER)

    assert orders == ["+L", "+U", "1", "1", "-U", "1", "-L", "1"]


def test_only_the_frames_of_the_part_are_pictured():
    orders = film_orders([Hold("", 4)], range(2, 4), FOLDER)

    assert orders == ["1", "1", "!film/00002.png", "1", "!film/00003.png"]


def test_the_game_stops_after_the_part():
    assert film_orders([Hold("", 9)], range(1, 2), FOLDER) == ["1", "!film/00001.png"]


def test_the_shares_cover_each_frame_once():
    assert [frame for share in shares(10, 3) for frame in share] == list(range(1, 11))
