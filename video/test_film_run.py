"""The orders given to the real game to film a part of the run."""

from pathlib import Path

from film_run import film_orders, shares
from hypothesis import given
from hypothesis import strategies as st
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


KEYS = st.sets(st.sampled_from("LRUDS")).map(lambda keys: "".join(sorted(keys)))


@given(st.lists(st.builds(Hold, keys=KEYS, frames=st.integers(1, 9)), max_size=12))
def test_the_game_always_holds_the_keys_of_the_run(holds):
    held, held_at_each_frame = set(), []
    for order in film_orders(holds, range(0), FOLDER):
        if order == "1":
            held_at_each_frame.append(set(held))
        elif order[0] == "+":
            held.add(order[1])
        else:
            held.remove(order[1])

    assert held_at_each_frame == [set(hold.keys) for hold in holds for _ in range(hold.frames)]


@given(st.integers(0, 3000), st.integers(1, 9))
def test_any_shares_cover_each_frame_once(frames, count):
    assert [frame for share in shares(frames, count) for frame in share] == list(range(1, frames + 1))
