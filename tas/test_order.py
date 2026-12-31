"""The order 15.11.1: who must die, and when."""

import pytest
from entrance import Entrance
from order import LEVEL, Enemy, NotInTheOrder, describe_entrance_of_the_order, enemies_to_kill


def picture(*order, enemies=((2, 350, 359), (3, 110, 179)), level=26):
    seen = {"level": level}
    for place in range(4):
        seen[f"to_kill_{place}"] = order[place] if place < len(order) else None
        number, x, y = enemies[place] if place < len(enemies) else (None, None, None)
        seen |= {f"enemy_{place}_number": number, f"enemy_{place}_x": x, f"enemy_{place}_y": y}
    return seen


def test_the_enemies_come_in_the_order_of_the_level_and_not_in_the_one_of_the_list():
    assert enemies_to_kill(picture(3, 2)) == [Enemy(3, 110, 179), Enemy(2, 350, 359)]


def test_nobody_is_left_once_the_order_is_done():
    assert enemies_to_kill(picture(enemies=())) == []


def test_an_enemy_of_the_order_that_has_disappeared_is_told():
    with pytest.raises(NotInTheOrder, match="enemy 3"):
        enemies_to_kill(picture(2, 3, enemies=((2, 350, 359),)))


def test_another_level_is_not_the_order():
    with pytest.raises(NotInTheOrder, match="level 25"):
        enemies_to_kill(picture(level=25))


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
        "lives": 12.0,
    }

    entrance = describe_entrance_of_the_order(Entrance(LEVEL, 67, before, before))

    assert entrance.startswith("level 15.11.1 options boost,noeffect igor 150.0 -201.0 ")
    assert entrance.endswith(" letters 0 rolls 0 shake 0.0 0.0 0.0 lives 12")
