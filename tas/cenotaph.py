"""The contrée « Le Cénotaphe de Byakuren »: seven rooms about the black lamp, and how to tell that they are finished."""

from collections.abc import Sequence
from dataclasses import dataclass
from itertools import groupby, pairwise
from pathlib import Path

from entrance import Entrance, describe_arrival
from levels import Level, level_of
from real_game import Picture
from run import Run
from scene import IGOR, WATCHED_TO_KNOW_THE_LEVEL

ROUTE = Path(__file__).with_name("cenotaphe_de_byakuren.json")
LEVELS = (
    Path(__file__).resolve().parents[1] / "games/cenotaphe/src/levels/deepnight/Dimension 10 - Le Cénotaphe de Byakuren"
)
WATCHED = WATCHED_TO_KNOW_THE_LEVEL | {"igor_is_dying": f"{IGOR}::fl_kill"}
DIMENSION = 1
ROOMS = range(1, 8)
ROOMS_OF_THE_FAST_GAME = range(1, 5)
"""The next ones swap the keys, or make Igor fall freely."""
BOMBS_OF_THE_BLACK_LAMP = 6
ROLLS_OF_THE_CONTREE_AT_EACH_FRAME = 2
"""Its own programs roll the dice, besides those of the game."""


class CenotaphMissed(Exception):
    pass


@dataclass(frozen=True)
class CenotaphDone:
    frames_of_the_rooms: dict[int, int]
    """From the exit of the room before."""


def room_of(level: Level | None) -> int:
    """A level of the dimension of the cenotaph. Its hall is level 1."""
    return int(level or 0) - 1


def file_of_the_room(room: int) -> Path:
    return next(LEVELS.glob(f"{room:02} - *.lvl"))


def level_file(level: Level) -> Path | None:
    """The levels before the cenotaph have no enemy on the way of Igor."""
    return file_of_the_room(room_of(level)) if room_of(level) in ROOMS else None


def check_cenotaph(pictures: Sequence[Picture]) -> CenotaphDone:
    """Igor must go through the rooms in order, then take the portal of the last one, which ends the game."""
    for frame, (before, after) in enumerate(pairwise(pictures), start=1):
        if after["igor_is_dying"] and not before["igor_is_dying"]:
            raise CenotaphMissed(f"Igor dies at frame {frame}")
    places = [(place, len(list(stay))) for place, stay in groupby(pictures, key=_place)]
    frames_of_the_rooms = {room_of(level): frames for (dimension, level), frames in places if dimension == DIMENSION}
    for room in ROOMS:
        if room not in frames_of_the_rooms:
            raise CenotaphMissed(f"Igor never enters room {room}")
    (last_dimension, last_level), _ = places[-1]
    if last_dimension == DIMENSION:
        raise CenotaphMissed(f"Igor stays in room {room_of(last_level)}")
    return CenotaphDone({room: frames_of_the_rooms[room] for room in ROOMS})


def _place(picture: Picture) -> tuple[int, Level | None]:
    """Igor has left a room as soon as a portal takes him."""
    behind_a_portal = picture.get("dimension_behind_the_portal")
    dimension = picture["dimension"] if behind_a_portal is None else behind_a_portal
    return int(dimension or 0), level_of(picture)


def tell_cenotaph(_: Run, pictures: Sequence[Picture]) -> None:
    done = check_cenotaph(pictures)
    for room, frames in done.frames_of_the_rooms.items():
        print(f"room {room}: {frames} frames")
    print(f"Igor finishes the contrée: {len(pictures)} frames from the menu")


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
