"""What it takes to finish a contrée of the players, whatever its levels are."""

import pytest
from contree import ContreeMissed, Place, check_contree

MAIN, END = 0, 1
CAVE, HALL, THRONE = Place(MAIN, 21, "the cave"), Place(END, 1, "the hall"), Place(END, 4, "the throne")
PLACES = [CAVE, HALL, THRONE]
BEYOND_THE_LAST_PORTAL = Place(MAIN, 666, "nowhere")


def seen(place, *, dying=False):
    return {"level": place.level, "dimension": place.dimension, "igor_is_dying": dying}


def test_the_contree_is_finished_when_the_last_portal_takes_igor_away():
    frames = check_contree([seen(CAVE), seen(HALL), seen(THRONE), seen(THRONE), seen(BEYOND_THE_LAST_PORTAL)], PLACES)

    assert frames == {"the cave": 1, "the hall": 1, "the throne": 2}


def test_the_portal_takes_igor_away_before_the_next_level_is_there():
    leaving = seen(THRONE) | {"dimension_behind_the_portal": MAIN, "level_behind_the_portal": 666}

    assert check_contree([seen(CAVE), seen(HALL), seen(THRONE), leaving], PLACES)["the throne"] == 1


def test_the_contree_is_finished_when_the_game_saves_the_score():
    score_is_saved = seen(THRONE) | {"saved_scores": 1.0}

    assert check_contree([seen(CAVE), seen(HALL), seen(THRONE), score_is_saved], PLACES)["the throne"] == 1


def test_igor_has_to_take_the_last_portal():
    with pytest.raises(ContreeMissed, match="stays in the throne"):
        check_contree([seen(CAVE), seen(HALL), seen(THRONE)], PLACES)


def test_igor_has_to_go_everywhere():
    with pytest.raises(ContreeMissed, match="never enters the hall"):
        check_contree([seen(CAVE), seen(THRONE), seen(BEYOND_THE_LAST_PORTAL)], PLACES)


def test_igor_must_not_die():
    with pytest.raises(ContreeMissed, match="dies at frame 2"):
        check_contree([seen(CAVE), seen(HALL), seen(HALL, dying=True)], PLACES)


def test_two_levels_of_different_dimensions_may_have_the_same_number():
    first_level, first_hall = Place(MAIN, 1, "the first level"), Place(END, 1, "the first hall")
    with pytest.raises(ContreeMissed, match="never enters the first hall"):
        check_contree([seen(first_level), seen(BEYOND_THE_LAST_PORTAL)], [first_level, first_hall])
