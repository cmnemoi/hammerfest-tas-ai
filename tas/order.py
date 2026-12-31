"""The order 15.11.1 of Les derniers ordres: how to reach it from the menu, and which enemies must die, in order.

As a program, it goes there in the real game and tells these enemies.

Usage: order.py
"""

from dataclasses import dataclass

from game_files import DERNIERS_ORDRES, prepare
from real_game import Hold, Picture, RealGame
from scene import GAME

OPTIONS = ("boost",)
LEVEL = 26
ENEMIES = 4
WAY_FROM_THE_MENU = (
    Hold("", 20),
    Hold("R", 25),
    Hold("", 34),
    Hold("L", 20),
    Hold("", 163),
)
"""Falls along the right side of the hub, enters the portal 15.11.1 and falls through the room before the order."""

WATCHED = {
    "level": f"{GAME}::world::currentId",
    **{f"to_kill_{place}": f"{GAME}::perfectOrder::{place}" for place in range(ENEMIES)},
    **{f"enemy_{place}_number": f"{GAME}::lists::16::{place}::uniqId" for place in range(ENEMIES)},
    **{f"enemy_{place}_{axis}": f"{GAME}::lists::16::{place}::{axis}" for place in range(ENEMIES) for axis in "xy"},
}


class NotInTheOrder(Exception):
    pass


@dataclass(frozen=True)
class Enemy:
    number: int
    x: float
    y: float


def enemies_to_kill(picture: Picture) -> list[Enemy]:
    """The first one is the next that must die: any other death puts the level back to its beginning."""
    if picture["level"] != LEVEL:
        raise NotInTheOrder(f"this is level {picture['level']:.0f}, not level {LEVEL}")
    enemies = {
        number: Enemy(int(number), picture[f"enemy_{place}_x"], picture[f"enemy_{place}_y"])
        for place in range(ENEMIES)
        if (number := picture[f"enemy_{place}_number"]) is not None
    }
    numbers = [number for place in range(ENEMIES) if (number := picture[f"to_kill_{place}"]) is not None]
    for number in numbers:
        if number not in enemies:
            raise NotInTheOrder(f"enemy {number:.0f} must die but is not in the level")
    return [enemies[number] for number in numbers]


def main() -> None:
    with RealGame(prepare(OPTIONS, DERNIERS_ORDRES), watched=WATCHED) as game:
        arrived = game.play(game.beginning, WAY_FROM_THE_MENU).end
    for rank, enemy in enumerate(enemies_to_kill(arrived.picture), start=1):
        print(f"{rank}. enemy {enemy.number} at {enemy.x:.0f}, {enemy.y:.0f}")


if __name__ == "__main__":
    main()
