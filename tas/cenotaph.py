"""The contrée « Le Cénotaphe de Byakuren »: seven rooms about the black lamp, and how to tell that they are finished."""

from collections.abc import Sequence
from pathlib import Path

from contree import Place, tell_contree
from entrance import Entrance, describe_arrival
from levels import Level
from real_game import Picture
from run import Run

ROUTE = Path(__file__).with_name("cenotaphe_de_byakuren.json")
LEVELS = (
    Path(__file__).resolve().parents[1] / "games/cenotaphe/src/levels/deepnight/Dimension 10 - Le Cénotaphe de Byakuren"
)
DIMENSION = 1
ROOMS = range(1, 8)
PLACES = [Place(DIMENSION, level=room + 1, name=f"room {room}") for room in ROOMS]
"""Its hall is level 1."""
ROOMS_OF_THE_FAST_GAME = range(1, 5)
"""The next ones swap the keys, or make Igor fall freely."""
BOMBS_OF_THE_BLACK_LAMP = 6
ROLLS_OF_THE_CONTREE_AT_EACH_FRAME = 2
"""Its own programs roll the dice, besides those of the game."""


def room_of(level: Level | None) -> int:
    """A level of the dimension of the cenotaph. Its hall is level 1."""
    return int(level or 0) - 1


def file_of_the_room(room: int) -> Path:
    return next(LEVELS.glob(f"{room:02} - *.lvl"))


def level_file(level: Level) -> Path | None:
    """The levels before the cenotaph have no enemy on the way of Igor."""
    return file_of_the_room(room_of(level)) if room_of(level) in ROOMS else None


def tell_cenotaph(_: Run, pictures: Sequence[Picture]) -> None:
    tell_contree(pictures, PLACES)


def describe_entrance_of_the_room(entrance: Entrance, options: Sequence[str]) -> str:
    """Empty for the rooms whose rules the fast game does not know: it cannot play them."""
    if room_of(entrance.level) not in ROOMS_OF_THE_FAST_GAME:
        return ""
    arrival = describe_arrival(entrance, options, level=f"cenotaphe-{room_of(entrance.level)}", letters=0, rolls=0)
    return (
        f"{arrival} lives {entrance.just_before_the_level['lives']:.0f}"
        f" bombs classic bombs_at_once {BOMBS_OF_THE_BLACK_LAMP}"
        f" rolls_at_each_frame {ROLLS_OF_THE_CONTREE_AT_EACH_FRAME}"
    )
