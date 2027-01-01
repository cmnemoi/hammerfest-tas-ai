"""The orders of Les derniers ordres: how to reach each one from the menu, and which enemies must die, in order."""

from collections.abc import Sequence
from dataclasses import dataclass
from itertools import dropwhile, pairwise
from pathlib import Path

from entrance import Entrance, describe_arrival
from game_files import DERNIERS_ORDRES, prepare
from real_game import Hold, Picture, RealGame
from run import Run, keys_of
from scene import GAME, IGOR

OPTIONS_THAT_CHANGE_THE_GAME = ("boost",)
OPTIONS = (*OPTIONS_THAT_CHANGE_THE_GAME, "insight")
SHOW_THE_NUMBERS = (Hold("", 10), Hold("X", 2), Hold("", 8))
"""With the option insight, the first press on X puts its number on each enemy, instead of an outline around the next."""

POINTS_OF_THE_SMALLEST_CRYSTAL = 2_500
ENEMIES_FOR_THE_LARGEST_CRYSTAL = 10


@dataclass(frozen=True)
class Order:
    name: str
    level: int
    enemies: int
    """All those that must die, with the children that some of them leave."""
    way_to_the_room_before: tuple[Hold, ...]
    """Igor falls along a side of the hub, enters the portal and stays in the room before the order."""

    @property
    def room_before(self) -> int:
        return self.level - 1

    @property
    def points_of_the_crystal(self) -> int:
        return POINTS_OF_THE_SMALLEST_CRYSTAL * min(self.enemies, ENEMIES_FOR_THE_LARGEST_CRYSTAL) ** 2

    @property
    def route(self) -> Path:
        return Path(__file__).with_name(f"order_{self.name}.json")

    @property
    def level_file(self) -> Path:
        levels = Path(__file__).resolve().parents[1] / "hammerfest-tas/games/derniers-ordres/src/levels"
        return levels / f"deepnight/{self.name}/01.lvl"

    @property
    def watched(self) -> dict[str, str]:
        return {
            "level": f"{GAME}::world::currentId",
            "lives": f"{IGOR}::lives",
            "score": f"{IGOR}::score",
            **{f"to_kill_{place}": f"{GAME}::perfectOrder::{place}" for place in range(self.enemies)},
        }

    def numbers_to_kill(self, picture: Picture) -> list[int]:
        return [int(number) for place in range(self.enemies) if (number := picture[f"to_kill_{place}"]) is not None]


ORDERS = {
    order.name: order
    for order in (
        Order(
            "15.11.1",
            level=26,
            enemies=4,
            way_to_the_room_before=(*SHOW_THE_NUMBERS, Hold("R", 25), Hold("", 34), Hold("L", 20), Hold("", 60)),
        ),
        Order(
            "82.1",
            level=41,
            enemies=5,
            way_to_the_room_before=(
                *SHOW_THE_NUMBERS,
                Hold("L", 25),
                Hold("", 50),
                Hold("R", 20),
                Hold("", 54),
                Hold("L", 14),
            ),
        ),
        Order(
            "82.2",
            level=44,
            enemies=5,
            way_to_the_room_before=(*SHOW_THE_NUMBERS, Hold("R", 25), Hold("", 54), Hold("L", 15), Hold("", 40)),
        ),
        Order(
            "82.3",
            level=47,
            enemies=7,
            way_to_the_room_before=(
                *SHOW_THE_NUMBERS,
                Hold("L", 25),
                Hold("", 58),
                Hold("R", 20),
                Hold("", 54),
                Hold("L", 12),
            ),
        ),
        Order(
            "54.6",
            level=56,
            enemies=11,
            way_to_the_room_before=(*SHOW_THE_NUMBERS, Hold("R", 25), Hold("", 67), Hold("L", 20), Hold("", 40)),
        ),
        Order(
            "54.12.1G.8",
            level=59,
            enemies=18,
            way_to_the_room_before=(*SHOW_THE_NUMBERS, Hold("L", 25), Hold("", 72), Hold("R", 20), Hold("", 40)),
        ),
    )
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


def check_order(order: Order, pictures: Sequence[Picture]) -> OrderDone:
    """The pictures must go from a frame before the level to the crystal."""
    in_the_room = [picture for picture in pictures if picture["level"] == order.level]
    in_the_level = list(dropwhile(lambda picture: not order.numbers_to_kill(picture), in_the_room))
    if not in_the_level:
        raise OrderMissed(f"Igor never reaches level {order.name}")
    deaths = []
    for frame, (before, after) in enumerate(pairwise(in_the_level), start=1):
        if after["lives"] < before["lives"]:
            raise OrderMissed(f"Igor dies at frame {frame}")
        to_kill, left = order.numbers_to_kill(before), order.numbers_to_kill(after)
        killed = _killed_between(to_kill, left)
        if killed is None:
            raise OrderMissed(f"the level goes back to its beginning at frame {frame}")
        deaths += [Death(enemy, frame) for enemy in killed]
    last = in_the_level[-1]
    if enemies_left := order.numbers_to_kill(last):
        raise OrderMissed(f"enemies {', '.join(map(str, enemies_left))} are still alive")
    if last["score"] < order.points_of_the_crystal:
        raise OrderMissed("Igor does not take the crystal")
    frames_without_the_crystal = [picture for picture in in_the_level if picture["score"] < order.points_of_the_crystal]
    return OrderDone(deaths, len(frames_without_the_crystal))


def _killed_between(to_kill: Sequence[int], left: Sequence[int]) -> Sequence[int] | None:
    """The first ones die, and children can come after the last one. Nothing when the enemies are not the same any more."""
    if not left:
        return to_kill
    survivors = [number for number in to_kill if number in left]
    killed = to_kill[: len(to_kill) - len(survivors)]
    are_the_same = survivors and [*killed, *left[: len(survivors)]] == list(to_kill)
    return killed if are_the_same else None


def describe_entrance_of_the_order(order: Order, entrance: Entrance) -> str:
    """These levels have no place for any object: the option noeffect tells it to the fast game.

    The fast game shows nothing, so it does not know the option insight.
    """
    arrival = describe_arrival(
        entrance, (*OPTIONS_THAT_CHANGE_THE_GAME, "noeffect"), level=order.name, letters=0, rolls=0
    )
    return f"{arrival} lives {entrance.just_before_the_level['lives']:.0f}"


def play_order(order: Order, run: Run) -> OrderDone:
    """In the real game, from the menu."""
    with RealGame(
        prepare(run.options, DERNIERS_ORDRES),
        watched=order.watched,
        time_of_the_first_roll=run.time_of_the_first_roll,
    ) as game:
        return check_order(order, game.play(game.beginning, keys_of(run.levels)).pictures)


def tell_order(order: Order, pictures: Sequence[Picture]) -> None:
    done = check_order(order, pictures)
    for death in done.deaths:
        print(f"frame {death.frame}: enemy {death.enemy} dies")
    print(f"frame {done.frames_until_the_crystal}: Igor takes the crystal, {order.points_of_the_crystal:,} points")
