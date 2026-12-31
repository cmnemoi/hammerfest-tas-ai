"""The order 15.11.1 of Les derniers ordres: how to reach it from the menu, and which enemies must die, in order.

As a program, it plays tas/order_15.11.1.json in the real game in one go, from the menu, and checks that the
order is done.

Usage: order.py
"""

from collections.abc import Sequence
from dataclasses import dataclass
from itertools import dropwhile, pairwise
from pathlib import Path

from entrance import Entrance, describe_arrival
from game_files import DERNIERS_ORDRES, prepare
from real_game import Hold, Picture, RealGame
from run import Run, keys_of, read_run
from scene import GAME, IGOR

ROUTE = Path(__file__).with_name("order_15.11.1.json")
OPTIONS = ("boost",)
LEVEL = 26
ROOM_BEFORE_THE_ORDER = 25
NAME = "15.11.1"
ENEMIES = 4
POINTS_OF_THE_CRYSTAL = 40_000
WAY_FROM_THE_MENU = (
    Hold("", 20),
    Hold("R", 25),
    Hold("", 34),
    Hold("L", 20),
    Hold("", 163),
)
"""Falls along the right side of the hub, enters the portal 15.11.1 and falls through the room before the order."""

WAY_TO_THE_ROOM_BEFORE = (*WAY_FROM_THE_MENU[:-1], Hold("", 60))

WATCHED = {
    "level": f"{GAME}::world::currentId",
    "lives": f"{IGOR}::lives",
    "score": f"{IGOR}::score",
    **{f"to_kill_{place}": f"{GAME}::perfectOrder::{place}" for place in range(ENEMIES)},
}


class OrderMissed(Exception):
    pass


@dataclass(frozen=True)
class Death:
    enemy: int
    frame: int
    """Frames count from the moment the level becomes playable."""


@dataclass(frozen=True)
class OrderDone:
    deaths: list[Death]
    frames_until_the_crystal: int


def numbers_to_kill(picture: Picture) -> list[int]:
    return [int(number) for place in range(ENEMIES) if (number := picture[f"to_kill_{place}"]) is not None]


def check_order(pictures: Sequence[Picture]) -> OrderDone:
    """The pictures must go from a frame before the level to the crystal."""
    in_the_room = [picture for picture in pictures if picture["level"] == LEVEL]
    in_the_level = list(dropwhile(lambda picture: not numbers_to_kill(picture), in_the_room))
    if not in_the_level:
        raise OrderMissed(f"Igor never reaches level {NAME}")
    deaths = []
    for frame, (before, after) in enumerate(pairwise(in_the_level), start=1):
        if after["lives"] < before["lives"]:
            raise OrderMissed(f"Igor dies at frame {frame}")
        to_kill, left = numbers_to_kill(before), numbers_to_kill(after)
        killed = to_kill[: len(to_kill) - len(left)]
        if killed + left != to_kill:
            raise OrderMissed(f"the level goes back to its beginning at frame {frame}")
        deaths += [Death(enemy, frame) for enemy in killed]
    last = in_the_level[-1]
    if enemies_left := numbers_to_kill(last):
        raise OrderMissed(f"enemies {', '.join(map(str, enemies_left))} are still alive")
    if last["score"] < POINTS_OF_THE_CRYSTAL:
        raise OrderMissed("Igor does not take the crystal")
    frames_without_the_crystal = [picture for picture in in_the_level if picture["score"] < POINTS_OF_THE_CRYSTAL]
    return OrderDone(deaths, len(frames_without_the_crystal))


def describe_entrance_of_the_order(entrance: Entrance) -> str:
    """The level has no place for any object: the option noeffect tells it to the fast game."""
    arrival = describe_arrival(entrance, (*OPTIONS, "noeffect"), level=NAME, letters=0, rolls=0)
    return f"{arrival} lives {entrance.just_before_the_level['lives']:.0f}"


def play_order(run: Run) -> OrderDone:
    """In the real game, from the menu."""
    with RealGame(
        prepare(run.options, DERNIERS_ORDRES),
        watched=WATCHED,
        time_of_the_first_roll=run.time_of_the_first_roll,
    ) as game:
        return check_order(game.play(game.beginning, keys_of(run.levels)).pictures)


def main() -> None:
    done = play_order(read_run(ROUTE))
    for death in done.deaths:
        print(f"frame {death.frame}: enemy {death.enemy} dies")
    print(f"frame {done.frames_until_the_crystal}: Igor takes the crystal, {POINTS_OF_THE_CRYSTAL:,} points")


if __name__ == "__main__":
    main()
