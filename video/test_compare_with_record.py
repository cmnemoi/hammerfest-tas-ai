from itertools import islice

import pytest
from compare_with_record import BLAST_FRAMES, FRAMES_BETWEEN_LEVELS, DrawnPlan, held_on_last_picture
from PIL import Image

BACKGROUND = Image.new("RGB", (504, 624), "#604020")
IGOR = {"kind": "igor", "x": 300, "y": 400, "state": "healthy", "facing": 1, "weapon": 1}


def bomb(x, y):
    return {"kind": "bomb", "x": x, "y": y, "state": "healthy", "facing": 1, "weapon": 1}


def blasts_after(*frames):
    plan = DrawnPlan([[IGOR, *bombs] for bombs in frames], BACKGROUND)
    list(plan.pictures())
    return [(blast.x, blast.y) for blast in plan.blasts]


def test_a_bomb_that_disappears_leaves_a_blast():
    assert blasts_after([bomb(100, 200)], []) == [(100, 200)]


def test_a_bomb_that_moves_does_not_explode():
    assert blasts_after([bomb(100, 200)], [bomb(110, 215)]) == []


def test_a_bomb_that_goes_through_a_teleporter_does_not_explode():
    assert blasts_after([bomb(180, 100)], [bomb(180, 340)]) == []


def test_only_the_missing_bomb_explodes():
    assert blasts_after([bomb(100, 200), bomb(300, 200)], [bomb(300, 200)]) == [(100, 200)]


def test_a_blast_fades_away():
    assert blasts_after([bomb(100, 200)], *[[]] * (BLAST_FRAMES + 1)) == []


def test_the_clock_of_a_plan_includes_the_transition_between_levels():
    plan = DrawnPlan([[IGOR]] * 14, BACKGROUND)

    assert plan.duration == pytest.approx((FRAMES_BETWEEN_LEVELS + 14) / 40)
    assert len(list(plan.pictures())) == FRAMES_BETWEEN_LEVELS + 14


def test_the_last_picture_stays_when_one_side_finishes_first():
    first, last = Image.new("RGB", (1, 1), "white"), Image.new("RGB", (1, 1), (100, 100, 100))

    shown = [picture.getpixel((0, 0)) for picture in islice(held_on_last_picture(iter([first, last])), 4)]

    assert shown == [(255, 255, 255), (100, 100, 100), (40, 40, 40), (40, 40, 40)]
