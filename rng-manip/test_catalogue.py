"""The catalogue of the tool follows the source of the game."""

from write_catalogue import CATALOGUE, in_javascript, read_catalogue


def test_the_catalogue_is_up_to_date():
    assert CATALOGUE.read_text() == in_javascript(read_catalogue())


def test_a_complete_account_can_draw_the_effects_that_the_fast_game_knows():
    assert len(read_catalogue()["effects"]) == 78


def test_level_2_has_one_enemy_and_its_lowest_platform_is_on_row_15():
    level = read_catalogue()["levels"][2]
    assert level["enemies"] == 1
    assert level["rows"][15] == "...##############..."


def test_level_6_has_a_ray_that_changes_the_bombs_of_igor():
    assert read_catalogue()["levels"][6]["ray"] == [[2, 18], [2, 19]]


def test_the_ray_is_not_a_ground():
    assert read_catalogue()["levels"][6]["rows"][18] == "...................."
