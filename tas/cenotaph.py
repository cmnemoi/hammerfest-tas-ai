"""The contrée « Le Cénotaphe de Byakuren »: seven rooms about the black lamp, and how to tell that they are finished."""

from collections.abc import Sequence
from pathlib import Path

from contree import Place
from entrance import Entrance
from game_files import CENOTAPHE_DE_BYAKUREN as FILES
from levels import Itinerary, Level
from superplay import Superplay, describe_arrival_in_a_contree

ROUTE = Path(__file__).with_name("cenotaphe_de_byakuren.json")
LEVELS = (
    Path(__file__).resolve().parents[1] / "games/cenotaphe/src/levels/deepnight/Dimension 10 - Le Cénotaphe de Byakuren"
)
ITINERARY = Itinerary((0, 10, *range(1, 9)))
"""Level 10 leads to the cenotaph, another dimension where the count starts again from 1."""
DIMENSION = 1
ROOMS = range(1, 8)
PLACES = [Place(DIMENSION, level=room + 1, name=f"room {room}") for room in ROOMS]
"""Its hall is level 1."""
ROOMS_OF_THE_FAST_GAME = range(1, 5)
"""The next ones swap the keys, or make Igor fall freely."""
RULES = "bombs classic bombs_at_once 6 rolls_at_each_frame 2"
"""The black lamp gives six bombs, and the programs of the contrée roll the dice too."""


def room_of(level: Level | None) -> int:
    """A level of the dimension of the cenotaph. Its hall is level 1."""
    return int(level or 0) - 1


def file_of_the_room(room: int) -> Path:
    return next(LEVELS.glob(f"{room:02} - *.lvl"))


def level_file(level: Level) -> Path | None:
    """The levels before the cenotaph have no enemy on the way of Igor."""
    return file_of_the_room(room_of(level)) if room_of(level) in ROOMS else None


def describe_entrance_of_the_room(entrance: Entrance, options: Sequence[str]) -> str:
    """Empty for the rooms whose rules the fast game does not know: it cannot play them."""
    if room_of(entrance.level) not in ROOMS_OF_THE_FAST_GAME:
        return ""
    level = f"cenotaphe-{room_of(entrance.level)}"
    return describe_arrival_in_a_contree(entrance, options, level=level, rules=RULES)


CENOTAPHE_DE_BYAKUREN = Superplay(ROUTE, FILES, ITINERARY, PLACES, level_file, describe_entrance_of_the_room)
