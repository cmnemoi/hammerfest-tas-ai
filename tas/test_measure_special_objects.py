"""The table of the special objects that the fast game reads."""

from measure_special_objects import SpecialObject, describe, read_rarities

OBJECTS = """
<family id="0"><item id="4" rarity="1"/><item id="0" rarity="0"/><item id="3" rarity="2" unlock="1"/></family>
<family id="5"><item id="40" rarity="1"/></family>
"""


def test_the_game_has_the_objects_of_the_families_of_the_player():
    assert read_rarities(OBJECTS, families=[0]) == {0: 0, 3: 2, 4: 1}


def test_the_objects_are_in_the_order_of_their_numbers():
    assert list(read_rarities(OBJECTS, families=[5, 0])) == [0, 3, 4, 40]


def test_the_table_is_written_in_rust():
    table = describe({3: SpecialObject(rarity=2, sizes=[(24.65, 24.75), (24.0, 25.0)])})

    assert "    Picture { number: 3, rarity: 2, sizes: &[(24.65, 24.75), (24.0, 25.0)] },\n" in table
