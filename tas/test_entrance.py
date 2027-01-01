import pytest
from entrance import NeverEntered, describe_entrance, find_entrance
from scene import WATCHED_BETWEEN_LEVELS, WATCHED_TO_KNOW_THE_LEVEL

TRANSITION = {"is_locked": True, "cycles_per_frame": 0.8003}


LOCKED, PLAYED = True, False


def picture(level, is_locked, **seen):
    return {"level": float(level), "is_locked": is_locked, "cycles_per_frame": 0.8004} | seen


def test_the_entrance_is_just_before_the_level_is_played():
    pictures = [picture(10, PLAYED), picture(11, LOCKED), picture(11, LOCKED), picture(11, PLAYED), picture(11, PLAYED)]

    assert find_entrance(pictures, level=11).frames_before_the_level == 3


def test_the_previous_level_does_not_count():
    pictures = [picture(10, PLAYED), picture(11, LOCKED), picture(11, PLAYED)]

    assert find_entrance(pictures, level=11).frames_before_the_level == 2


def test_a_level_that_never_starts_is_an_error():
    with pytest.raises(NeverEntered):
        find_entrance([picture(10, PLAYED), picture(11, LOCKED)], level=11)


def test_an_entrance_is_described_with_all_that_the_level_inherits():
    exit_frame = picture(11, LOCKED, cycles_per_frame=0.8007)
    between_the_levels = picture(
        11,
        LOCKED,
        igor_x=12.5,
        igor_y=-201.0,
        igor_speed_x=-5.5,
        igor_speed_y=0.0,
        igor_shield=0.0,
        best_combo=0.0,
        igor_direction=-1.0,
        igor_fall_start=310.5,
        dice=42,
        shake_left=8.2,
        shake_power=3.0,
        shake_total=10.0,
        is_bomb_key_locked=False,
        is_down_key_locked=False,
        cycles_per_frame=0.8003,
    )
    entrance = find_entrance([picture(10, LOCKED), exit_frame, between_the_levels, picture(11, PLAYED)], level=11)

    assert describe_entrance(entrance, ["nightmare", "boost"]) == (
        "level 11 options nightmare,boost igor 12.5 -201.0 speed -5.5 0.0 facing -1.0 falling_from 310.5 shield 0.0"
        " cycles 0.8003 friction 0.8007 dice 42 letters 1 rolls 4 shake 8.2 3.0 10.0"
    )


@pytest.mark.parametrize(
    ("seen", "is_told"),
    [
        ({"igor_is_knocked": True, "igor_knock_left": 7.2}, True),
        ({"igor_is_knocked": False, "igor_knock_left": 7.2}, False),
    ],
)
def test_igor_arrives_knocked_when_his_own_bomb_threw_him_out_of_the_previous_level(seen, is_told):
    nothing_special = dict.fromkeys(WATCHED_BETWEEN_LEVELS.keys() - WATCHED_TO_KNOW_THE_LEVEL.keys(), 0.0)
    arrival = nothing_special | {"dice": 42, "level": 11.0} | seen
    pictures = [arrival | {"is_locked": LOCKED}, arrival | {"is_locked": PLAYED}]

    description = describe_entrance(find_entrance(pictures, level=11), ["bombexpert"])

    assert (" knocked 7.2" in description) == is_told


def test_a_key_still_locked_by_the_previous_level_is_told():
    seen = dict.fromkeys([*WATCHED_BETWEEN_LEVELS, "dice"]) | {"is_bomb_key_locked": True, "is_down_key_locked": True}
    entrance = find_entrance(
        [seen | picture(79, LOCKED), seen | picture(80, LOCKED), seen | picture(80, PLAYED)], level=80
    )

    assert describe_entrance(entrance, ["nightmare", "boost"]).endswith(" locked_keys DS")


def test_the_warp_rolls_the_dice_once_more_than_a_normal_entrance():
    seen = dict.fromkeys([*WATCHED_BETWEEN_LEVELS, "dice"])
    entrance = find_entrance(
        [seen | picture(0, LOCKED), seen | picture(10, LOCKED), seen | picture(10, PLAYED)], level=10
    )

    assert " rolls 5 " in describe_entrance(entrance, ["nightmare", "boost"])


def test_igor_can_leave_a_level_while_he_is_still_going_up():
    seen = dict.fromkeys([*WATCHED_BETWEEN_LEVELS, "dice"]) | {"igor_fall_start": None}
    entrance = find_entrance(
        [seen | picture(10, LOCKED), seen | picture(11, LOCKED), seen | picture(11, PLAYED)], level=11
    )

    assert " falling_from - " in describe_entrance(entrance, ["nightmare", "boost"])


@pytest.mark.parametrize(("best_combo", "letters"), [(0.0, 1), (1.0, 1), (2.0, 2), (4.0, 4)])
def test_enemies_killed_together_give_more_letters_to_draw(best_combo, letters):
    seen = dict.fromkeys([*WATCHED_BETWEEN_LEVELS, "dice"]) | {"best_combo": best_combo}
    entrance = find_entrance(
        [seen | picture(10, LOCKED), seen | picture(11, LOCKED), seen | picture(11, PLAYED)], level=11
    )

    assert f" letters {letters} rolls 4 " in describe_entrance(entrance, ["nightmare", "boost"])


def test_what_has_not_happened_yet_counts_as_zero():
    seen = dict.fromkeys([*WATCHED_BETWEEN_LEVELS, "dice"])
    entrance = find_entrance(
        [seen | picture(10, LOCKED), seen | picture(11, LOCKED), seen | picture(11, PLAYED)], level=11
    )

    description = describe_entrance(entrance, ["noeffect"])

    assert " options noeffect " in description
    assert " shield 0.0 " in description
    assert description.endswith(" shake 0.0 0.0 0.0")


def through_the_portal_of_level_97(**seen):
    unknown = dict.fromkeys([*WATCHED_BETWEEN_LEVELS, "dice"])
    taken = {"level_behind_the_portal": 126.0, "dimension_behind_the_portal": 1.0}
    return [
        unknown | picture(97, PLAYED),
        unknown | picture(97, LOCKED) | taken | {"cycles_per_frame": 0.8007},
        unknown | picture(126, LOCKED) | taken | {"dimension": 1.0} | seen,
        unknown | picture(126, PLAYED) | taken | {"dimension": 1.0},
    ]


def test_a_portal_drops_igor_at_the_place_of_the_player_and_knocks_him():
    entrance = find_entrance(through_the_portal_of_level_97(igor_x=355.0, igor_y=97.0, igor_speed_y=0.0), level="97.0")

    description = describe_entrance(entrance, ["noeffect"])

    assert description.startswith("level 97.0 options noeffect igor 210.0 159.0 speed 0.0 0.0 ")
    assert " falling_from - shield 0.0 cycles 0.8004 friction 0.8007 " in description
    assert description.endswith(" knocked 19.2 leaves_by portal")


def test_an_entrance_in_another_dimension_tells_the_level_that_igor_left():
    entrance = find_entrance(through_the_portal_of_level_97(level_of_the_main_dimension=97.0), level="97.0")

    assert " main_level 97 " in describe_entrance(entrance, ["noeffect"])


def test_igor_only_keeps_his_vertical_speed_through_a_portal():
    glide = {"igor_speed_x": -0.46, "igor_speed_y": -0.71}
    entrance = find_entrance(through_the_portal_of_level_97(**glide), level="97.0")

    assert " speed 0.0 -0.71 " in describe_entrance(entrance, ["noeffect"])


def test_the_game_forgets_the_portal_before_it_locks_igor():
    unknown = dict.fromkeys([*WATCHED_BETWEEN_LEVELS, "dice"])
    in_the_cave = unknown | {"dimension": 1.0}
    taken = {"level_behind_the_portal": 99.0, "dimension_behind_the_portal": 0.0}
    pictures = [
        in_the_cave | picture(126, PLAYED),
        in_the_cave | picture(126, PLAYED) | taken,
        unknown | picture(99, LOCKED),
        unknown | picture(99, PLAYED),
    ]

    description = describe_entrance(find_entrance(pictures, level=99), ["noeffect"])

    assert " igor 370.0 19.0 " in description
    assert description.endswith(" knocked 19.2")


def test_the_way_out_of_level_97_is_a_portal_but_igor_falls_into_it():
    seen = dict.fromkeys([*WATCHED_BETWEEN_LEVELS, "dice"])
    entrance = find_entrance(
        [seen | picture(96, LOCKED), seen | picture(97, LOCKED), seen | picture(97, PLAYED)], level=97
    )

    description = describe_entrance(entrance, ["noeffect"])

    assert " knocked " not in description
    assert description.endswith(" leaves_by portal")


def test_the_secret_passage_of_level_81_is_on_the_left():
    seen = dict.fromkeys([*WATCHED_BETWEEN_LEVELS, "dice"])
    entrance = find_entrance(
        [seen | picture(80, LOCKED), seen | picture(81, LOCKED), seen | picture(81, PLAYED)], level=81
    )

    description = describe_entrance(entrance, ["noeffect"])

    assert description.endswith(" leaves_by left")


def entrance_of_level_85(*, lives):
    seen = dict.fromkeys([*WATCHED_BETWEEN_LEVELS, "dice"]) | {"lives": lives}
    return find_entrance([seen | picture(84, LOCKED), seen | picture(85, LOCKED), seen | picture(85, PLAYED)], level=85)


def test_a_life_more_makes_the_next_levels_harder():
    assert describe_entrance(entrance_of_level_85(lives=7.0), []).endswith(" lives 7")


def test_the_lives_of_the_official_game_go_without_saying():
    assert " lives " not in describe_entrance(entrance_of_level_85(lives=6.0), [])


def test_a_level_without_items_rolls_no_dice_for_them():
    seen = dict.fromkeys([*WATCHED_BETWEEN_LEVELS, "dice"]) | {"best_combo": 3.0}
    entrance = find_entrance(
        [seen | picture(29, LOCKED), seen | picture(30, LOCKED), seen | picture(30, PLAYED)], level=30
    )

    assert " letters 0 rolls 0 " in describe_entrance(entrance, ["nightmare", "boost"])


@pytest.mark.parametrize(("level", "way_out"), [(13, True), (14, False), (30, False), (97, True)])
def test_igor_leaves_with_the_umbrellas_of_his_itinerary(level, way_out):
    seen = dict.fromkeys([*WATCHED_BETWEEN_LEVELS, "dice"])
    entrance = find_entrance(
        [seen | picture(level - 1, LOCKED), seen | picture(level, LOCKED), seen | picture(level, PLAYED)], level=level
    )

    assert describe_entrance(entrance, ["boost"]).endswith(" leaves_by umbrella") == way_out


def test_the_letters_collected_in_the_levels_before_are_told():
    seen = dict.fromkeys([*WATCHED_BETWEEN_LEVELS, "dice"]) | {"has_letter_R": True, "has_letter_S": True}
    entrance = find_entrance(
        [seen | picture(35, LOCKED), seen | picture(36, LOCKED), seen | picture(36, PLAYED)], level=36
    )

    assert describe_entrance(entrance, ["nightmare", "boost"]).endswith(" collected RS")
