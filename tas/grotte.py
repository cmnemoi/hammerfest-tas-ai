"""The contrée « La Grotte des Héros »: 22 levels full of fruits, then four rooms up to the throne of the heroes."""

from collections.abc import Sequence
from pathlib import Path

from contree import Place, tell_contree
from entrance import Entrance, describe_arrival
from levels import MAIN_DIMENSION, Level
from real_game import Picture
from run import Run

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
BOMBS_AT_ONCE = 3


def level_file(level: Level) -> Path:
    return LEVELS / f"{level:02}.lvl"


def tell_grotte(_: Run, pictures: Sequence[Picture]) -> None:
    tell_contree(pictures, PLACES)


def describe_entrance_of_the_level(entrance: Entrance, options: Sequence[str]) -> str:
    """Empty for the last level: the fast game cannot play it, nor the ascension."""
    if entrance.level == LAST_LEVEL:
        return ""
    arrival = describe_arrival(entrance, options, level=f"grotte-{entrance.level}", letters=0, rolls=0)
    return f"{arrival} lives {entrance.just_before_the_level['lives']:.0f} bombs_at_once {BOMBS_AT_ONCE}"
