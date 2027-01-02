"""How to tell that Igor finishes a contrée of the players: he goes everywhere, then takes its last portal."""

from collections.abc import Sequence
from dataclasses import dataclass
from itertools import groupby, pairwise

from levels import level_of
from real_game import Picture
from scene import GAME, IGOR, WATCHED_TO_KNOW_THE_LEVEL

WATCHED = WATCHED_TO_KNOW_THE_LEVEL | {
    "igor_is_dying": f"{IGOR}::fl_kill",
    "saved_scores": f"{GAME}::savedScores::length",
}
OUT_OF_THE_GAME = (-1, -1)


class ContreeMissed(Exception):
    pass


@dataclass(frozen=True)
class Place:
    dimension: int
    level: int
    """Its number in the dimension."""
    name: str


def check_contree(pictures: Sequence[Picture], places: Sequence[Place]) -> dict[str, int]:
    """How many frames Igor spends in each place, from the exit of the one before. He must not die.

    The game is over when a last portal leads nowhere, which shows the level before the portals again, or when the
    last room saves the score.
    """
    for frame, (before, after) in enumerate(pairwise(pictures), start=1):
        if after["igor_is_dying"] and not before["igor_is_dying"]:
            raise ContreeMissed(f"Igor dies at frame {frame}")
    names = {(place.dimension, place.level): place.name for place in places}
    stays = [(names.get(where), len(list(stay))) for where, stay in groupby(pictures, key=_where_igor_goes)]
    frames: dict[str, int] = {}
    for name, duration in stays:
        if name:
            frames.setdefault(name, duration)
    for place in places:
        if place.name not in frames:
            raise ContreeMissed(f"Igor never enters {place.name}")
    last_place = places[-1].name
    if stays[-1][0] == last_place:
        raise ContreeMissed(f"Igor stays in {last_place}")
    return {place.name: frames[place.name] for place in places}


def tell_contree(pictures: Sequence[Picture], places: Sequence[Place]) -> None:
    for name, frames in check_contree(pictures, places).items():
        print(f"{name}: {frames} frames")
    print(f"Igor finishes the contrée: {len(pictures)} frames from the menu")


def _where_igor_goes(picture: Picture) -> tuple[int, int]:
    """Igor has left a room as soon as a portal takes him, or as soon as the game saves his score: it is over."""
    if picture.get("saved_scores"):
        return OUT_OF_THE_GAME
    behind_a_portal = picture.get("dimension_behind_the_portal")
    dimension = picture["dimension"] if behind_a_portal is None else behind_a_portal
    return int(dimension or 0), int(level_of(picture) or 0)
