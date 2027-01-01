"""The catalogue of the tool follows the source of the game."""

import game_files
from write_catalogue import CATALOGUE, in_javascript, read_catalogue


def test_the_catalogue_is_up_to_date():
    assert CATALOGUE.read_text() == in_javascript(read_catalogue())


def test_a_player_who_did_every_quest_draws_from_the_families_of_a_complete_account():
    catalogue = read_catalogue()
    given = {family for quest in catalogue["quests"] for family in quest["gives"]}
    taken = {family for quest in catalogue["quests"] for family in quest["takes"]}
    drawn = {drawn["family"] for kind in ("effects", "points") for drawn in catalogue[kind]}
    families = ({*catalogue["first_families"]} | given) - taken
    assert families & drawn == drawn & {*game_files.FAMILIES_OF_A_COMPLETE_ACCOUNT}


def test_level_2_has_one_enemy_and_its_lowest_platform_is_on_row_15():
    level = read_catalogue()["levels"][2]
    assert level["enemies"] == 1
    assert level["rows"][15] == "...##############..."


def test_level_6_has_a_ray_that_changes_the_bombs_of_igor():
    assert read_catalogue()["levels"][6]["ray"] == [[2, 18], [2, 19]]


def test_the_ray_is_not_a_ground():
    assert read_catalogue()["levels"][6]["rows"][18] == "...................."
