from real_game import Hold
from record_scenes import without_the_first_frame


def test_the_first_frame_of_a_route_is_played_before_the_scene():
    assert without_the_first_frame([Hold("L", 3), Hold("RS", 2)]) == [Hold("L", 2), Hold("RS", 2)]


def test_a_first_key_held_for_one_frame_is_not_in_the_scene():
    assert without_the_first_frame([Hold("L", 1), Hold("RS", 2)]) == [Hold("RS", 2)]
