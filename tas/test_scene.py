import pytest
from scene import WATCHED, describe

LEVEL = 10
FIRST_ENEMY, SECOND_ENEMY = 501, 502


def picture(**seen):
    return (
        {name: None for name in WATCHED}
        | {
            "level": float(LEVEL),
            "dice": 77,
            "igor_x": 70.0,
            "igor_y": 139.0,
            "igor_is_dying": False,
            "lives": 6.0,
        }
        | seen
    )


def enemy(place, number, x=230.0, y=400.0, *, is_frozen=False, is_dying=False):
    return {
        f"enemy_{place}_number": float(number),
        f"enemy_{place}_x": x,
        f"enemy_{place}_y": y,
        f"enemy_{place}_is_frozen": is_frozen,
        f"enemy_{place}_is_dying": is_dying,
        f"enemy_{place}_is_knocked": False,
    }


def test_a_line_tells_the_keys_the_dice_and_where_igor_is():
    lines = describe([picture(igor_x=75.5)], keys=["RU"], level=LEVEL)

    assert lines == ["RU dice 77 igor 75.5 139.0"]


def test_no_key_is_written_with_a_dash():
    assert describe([picture()], keys=[""], level=LEVEL)[0].startswith("- ")


def test_enemies_are_told_with_their_state():
    lines = describe([picture(**enemy(0, FIRST_ENEMY, is_frozen=True))], keys=[""], level=LEVEL)

    assert lines == ["- dice 77 igor 70.0 139.0 enemy 230.0 400.0 frozen"]


def test_enemies_keep_their_order_when_one_of_them_disappears():
    both = picture(**enemy(0, FIRST_ENEMY), **enemy(1, SECOND_ENEMY, x=150.0))
    only_the_second = picture(**enemy(0, SECOND_ENEMY, x=151.0))

    lines = describe([both, only_the_second], keys=["", ""], level=LEVEL)

    assert lines[1] == "- dice 77 igor 70.0 139.0 enemy gone enemy 151.0 400.0 healthy"


def test_an_enemy_that_appears_later_is_told_after_the_others():
    alone = picture(**enemy(0, FIRST_ENEMY))
    with_a_child = picture(**enemy(0, FIRST_ENEMY), **enemy(1, SECOND_ENEMY, x=150.0))

    lines = describe([alone, with_a_child], keys=["", ""], level=LEVEL)

    assert lines == [
        "- dice 77 igor 70.0 139.0 enemy 230.0 400.0 healthy",
        "- dice 77 igor 70.0 139.0 enemy 230.0 400.0 healthy enemy 150.0 400.0 healthy",
    ]


def test_bombs_are_told_with_their_state():
    bomb = {"bomb_0_x": 70.0, "bomb_0_y": 137.0, "bomb_0_is_exploding": True}

    assert describe([picture(**bomb)], keys=["S"], level=LEVEL) == [
        "S dice 77 igor 70.0 139.0 bomb 70.0 137.0 exploding"
    ]


@pytest.mark.parametrize(
    ("seen", "state"),
    [
        ({}, "bare"),
        ({"boss_is_shielded": True}, "shielded"),
        ({"boss_is_shielded": True, "boss_is_untouchable": True}, "untouchable"),
        ({"boss_is_untouchable": True, "boss_is_dying": True}, "dying"),
    ],
)
def test_the_boss_is_told_with_its_state(seen, state):
    boss = {"boss_x": 200.0, "boss_y": 29.0}

    assert describe([picture(**boss, **seen)], keys=[""], level=LEVEL) == [
        f"- dice 77 igor 70.0 139.0 boss 200.0 29.0 {state}"
    ]


def test_the_story_stops_when_igor_dies():
    lines = describe([picture(igor_is_dying=True), picture()], keys=["", ""], level=LEVEL)

    assert lines == ["- died"]


def test_the_story_stops_when_igor_leaves_the_level():
    lines = describe([picture(level=11.0), picture(level=11.0)], keys=["L", "L"], level=LEVEL)

    assert lines == ["L left"]


def test_the_story_goes_on_when_igor_wins_a_life():
    lines = describe([picture(lives=6.0), picture(lives=7.0), picture(lives=6.0)], keys=["", "", ""], level=LEVEL)

    assert [line.split()[1] for line in lines] == ["dice", "dice", "died"]


def test_the_letters_that_igor_has_are_told_in_the_order_of_the_word():
    seen = picture(has_letter_L=True, has_letter_C=True)

    assert describe([seen], keys=[""], level=LEVEL) == ["- dice 77 igor 70.0 139.0 collected CL"]
