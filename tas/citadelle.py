"""The contrée « La Citadelle du Jugement »: 21 levels full of fruits, then a room where the game ends."""

from collections.abc import Sequence
from pathlib import Path

from contree import Place, tell_contree
from entrance import LEAVES_THROUGH_A_PORTAL, Entrance, describe_arrival
from levels import MAIN_DIMENSION, Level
from real_game import Picture
from run import Run

ROUTE = Path(__file__).with_name("citadelle_du_jugement.json")
LEVELS = Path(__file__).resolve().parents[1] / "games/citadelle-du-jugement/src/levels/adv_puits"
LAST_LEVEL = 20
"""Its route also holds the keys of the room of the end: nobody has to die there."""
END = 1
PLACES = [
    *(Place(MAIN_DIMENSION, level, f"level {level}") for level in range(LAST_LEVEL + 1)),
    Place(END, 1, "the end"),
]
BOMBS_AT_ONCE = 3


def level_file(level: Level) -> Path:
    return LEVELS / f"{level:02}.lvl"


def tell_citadelle(_: Run, pictures: Sequence[Picture]) -> None:
    tell_contree(pictures, PLACES)


def describe_entrance_of_the_level(entrance: Entrance, options: Sequence[str]) -> str:
    arrival = describe_arrival(entrance, options, level=f"citadelle-{entrance.level}", letters=0, rolls=0)
    way_out = LEAVES_THROUGH_A_PORTAL if entrance.level == LAST_LEVEL else ""
    return f"{arrival} lives {entrance.just_before_the_level['lives']:.0f} bombs_at_once {BOMBS_AT_ONCE}{way_out}"
