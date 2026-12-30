import pytest

from entrance import NeverEntered, describe_entrance, find_entrance

TRANSITION = {"enemies": 0.0, "cycles_per_frame": 0.8003}


def picture(level, enemies, **seen):
    return {"level": float(level), "enemies": float(enemies), "cycles_per_frame": 0.8004} | seen


def test_the_entrance_is_just_before_the_enemies_appear():
    pictures = [picture(10, 1), picture(11, 0), picture(11, 0), picture(11, 4), picture(11, 4)]

    assert find_entrance(pictures, level=11).frames_before_the_level == 3


def test_enemies_of_the_previous_level_do_not_count():
    pictures = [picture(10, 4), picture(11, 0), picture(11, 2)]

    assert find_entrance(pictures, level=11).frames_before_the_level == 2


def test_a_level_that_never_starts_is_an_error():
    with pytest.raises(NeverEntered):
        find_entrance([picture(10, 1), picture(11, 0)], level=11)


def test_an_entrance_is_described_with_all_that_the_level_inherits():
    exit_frame = picture(11, 0, cycles_per_frame=0.8007)
    between_the_levels = picture(
        11,
        0,
        igor_x=12.5,
        igor_y=-201.0,
        igor_speed_x=-5.5,
        igor_speed_y=0.0,
        igor_shield=0.0,
        dice=42,
        shake_left=8.2,
        shake_power=3.0,
        shake_total=10.0,
        cycles_per_frame=0.8003,
    )
    entrance = find_entrance([picture(10, 0), exit_frame, between_the_levels, picture(11, 4)], level=11)

    assert describe_entrance(entrance) == (
        "level 11 igor 12.5 -201.0 speed -5.5 0.0 shield 0.0 cycles 0.8003 friction 0.8007 dice 42 shake 8.2 3.0 10.0"
    )
