"""The order 15.11.1: who must die, and when."""

import pytest
from entrance import Entrance
from order import (
    ORDERS,
    Death,
    OrderMissed,
    check_order,
    describe_entrance_of_the_order,
)
from run import read_run

ORDER = ORDERS["15.11.1"]


def test_the_entrance_tells_the_fast_game_that_there_is_no_object_and_how_many_lives_igor_has():
    before = {
        "igor_x": 150.0,
        "igor_y": -201.0,
        "igor_speed_x": 0.0,
        "igor_speed_y": 0.0,
        "igor_direction": -1.0,
        "igor_fall_start": 219.0,
        "igor_shield": None,
        "cycles_per_frame": 0.8,
        "dice": 77,
        "shake_left": None,
        "shake_power": None,
        "shake_total": None,
        "is_bomb_key_locked": None,
        "is_down_key_locked": None,
        "lives": 12.0,
    }

    entrance = describe_entrance_of_the_order(
        ORDER, Entrance(ORDER.level, 67, before, before, is_through_a_portal=False)
    )

    assert entrance.startswith("level 15.11.1 options boost,noeffect igor 150.0 -201.0 ")
    assert entrance.endswith(" letters 0 rolls 0 shake 0.0 0.0 0.0 lives 12")


def pressed_before_the_order(order):
    way, _ = read_run(order.route).levels
    return [hold.keys for hold in way.holds].count("X")


@pytest.mark.parametrize("order", ORDERS.values(), ids=lambda order: order.name)
def test_each_enemy_shows_its_number(order):
    """The first press changes the outline around the next enemy for the numbers, and another would remove them."""
    assert "insight" in read_run(order.route).options
    assert pressed_before_the_order(order) == 1


def played(*order, lives=12, score=0, level=ORDER.level):
    left = {f"to_kill_{place}": order[place] if place < len(order) else None for place in range(4)}
    return {"level": level, "lives": lives, "score": score, **left}


CRYSTAL_TAKEN = played(score=40_000)


def test_the_order_is_done_when_the_enemies_die_in_turn_and_igor_takes_the_crystal():
    pictures = [played(2, 3, 4), played(3, 4), played(3, 4), played(4), played(), CRYSTAL_TAKEN]

    done = check_order(ORDER, pictures)

    assert done.deaths == [Death(2, frame=1), Death(3, frame=3), Death(4, frame=4)]
    assert done.frames_until_the_crystal == 5


def test_enemies_can_die_at_the_same_frame():
    done = check_order(ORDER, [played(2, 3), played(), CRYSTAL_TAKEN])

    assert done.deaths == [Death(2, frame=1), Death(3, frame=1)]


def test_the_frames_count_from_the_arrival_in_the_level():
    falling_into_the_level = played()

    done = check_order(ORDER, [played(level=25), falling_into_the_level, played(2), played(2), played(), CRYSTAL_TAKEN])

    assert done.deaths == [Death(2, frame=2)]


def test_a_level_put_back_to_its_beginning_is_not_a_success():
    with pytest.raises(OrderMissed, match="beginning"):
        check_order(ORDER, [played(2, 3), played(3), played(2, 3), played(), CRYSTAL_TAKEN])


def test_the_children_of_a_dead_enemy_must_die_last():
    done = check_order(
        ORDER, [played(2, 3), played(3), played(3, 4, 5), played(4, 5), played(5), played(), CRYSTAL_TAKEN]
    )

    assert [death.enemy for death in done.deaths] == [2, 3, 4, 5]


def test_an_enemy_can_die_when_the_children_of_another_one_appear():
    done = check_order(ORDER, [played(2, 3), played(3, 4), played(4), played(), CRYSTAL_TAKEN])

    assert done.deaths == [Death(2, frame=1), Death(3, frame=2), Death(4, frame=3)]


def test_a_level_put_back_to_its_beginning_has_only_new_enemies():
    with pytest.raises(OrderMissed, match="beginning"):
        check_order(ORDER, [played(2, 3), played(3), played(4, 5), played(5), played(), CRYSTAL_TAKEN])


def test_the_order_must_have_begun():
    with pytest.raises(OrderMissed, match="never reaches"):
        check_order(ORDER, [played(level=25)])


def test_igor_must_not_die():
    with pytest.raises(OrderMissed, match="dies at frame 1"):
        check_order(ORDER, [played(2), played(2, lives=11), played(lives=11), played(lives=11, score=40_000)])


def test_an_enemy_left_is_told():
    with pytest.raises(OrderMissed, match="enemies 3, 4"):
        check_order(ORDER, [played(2, 3, 4), played(3, 4)])


def test_igor_must_take_the_crystal():
    with pytest.raises(OrderMissed, match="crystal"):
        check_order(ORDER, [played(2), played(), played()])


def test_five_enemies_make_a_larger_crystal():
    assert ORDERS["82.2"].points_of_the_crystal == 62_500


def test_a_crystal_is_never_larger_than_the_one_of_ten_enemies():
    assert ORDERS["54.6"].enemies == 11
    assert ORDERS["54.6"].points_of_the_crystal == 250_000


def test_the_children_of_the_apricots_count_in_the_order_that_has_some():
    assert ORDERS["54.12.1G.8"].enemies == 18
    assert ORDERS["54.12.1G.8"].points_of_the_crystal == 250_000
