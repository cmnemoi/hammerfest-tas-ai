"""The contrée « La Grotte des Héros »: 22 levels full of fruits, then four rooms up to the throne of the heroes."""

from collections.abc import Sequence
from pathlib import Path

from contree import Place
from entrance import Entrance
from game_files import GROTTE_DES_HEROS as FILES
from levels import MAIN_DIMENSION, Itinerary, Level
from superplay import Superplay, describe_arrival_in_a_contree

ROUTE = Path(__file__).with_name("grotte_des_heros.json")
LEVELS = Path(__file__).resolve().parents[1] / "games/grotte-des-heros/src/levels/adv_puits"
LAST_LEVEL = 21
"""Its route also holds the keys of the ascension: nobody has to die there."""
ASCENSION = 1
ROOMS_OF_THE_ASCENSION = range(1, 5)
PLACES = [
    *(Place(MAIN_DIMENSION, level, f"level {level}") for level in range(LAST_LEVEL + 1)),
    *(Place(ASCENSION, room, f"ascension {room}") for room in ROOMS_OF_THE_ASCENSION),
]
RULES = "bombs_at_once 3"


def level_file(level: Level) -> Path:
    return LEVELS / f"{level:02}.lvl"


def describe_entrance_of_the_level(entrance: Entrance, options: Sequence[str]) -> str:
    """Empty for the last level: the fast game cannot play it, nor the ascension."""
    if entrance.level == LAST_LEVEL:
        return ""
    return describe_arrival_in_a_contree(entrance, options, level=f"grotte-{entrance.level}", rules=RULES)


GROTTE_DES_HEROS = Superplay(
    ROUTE,
    FILES,
    Itinerary(tuple(range(LAST_LEVEL + 1))),
    PLACES,
    level_file,
    describe_entrance_of_the_level,
    levels_that_need_an_ambush=(12, 16),
)
