"""Measures every picture of every enemy in the real game, for the collisions of the fast game.

Usage: measure_enemies.py fast-game/src/enemy/look/sizes.rs
"""

import subprocess
import sys
from collections.abc import Mapping, Sequence
from dataclasses import dataclass
from pathlib import Path

from game_files import prepare
from real_game import Hold, RealGame
from run import ROUTE, read_run
from scene import GAME

FRAMES_TO_LET_THE_LEVEL_START = 60
PLACE = (10, 5)
ENEMY = f"{GAME}::lists::16::0"
WATCHED = {
    "width": f"{ENEMY}::_width",
    "height": f"{ENEMY}::_height",
    "animations": f"{ENEMY}::_totalframes",
    "pictures": f"{ENEMY}::sub::_totalframes",
}
NUMBERS_IN_THE_GAME = {
    "apple": 0,
    "cherry": 1,
    "banana": 2,
    "pineapple": 4,
    "apricot": 5,
    "small_apricot": 6,
    "pear": 7,
    "walking_bomb": 8,
    "orange": 9,
    "strawberry": 10,
    "lemon": 11,
    "whale": 12,
    "lychee": 17,
    "kiwi": 18,
    "peeled_lychee": 19,
}

type Size = tuple[float, float]


@dataclass(frozen=True)
class Animation:
    sizes: Sequence[Size]


def measure(game: RealGame, number: int) -> list[Animation]:
    started = game.play(game.beginning, [Hold("", FRAMES_TO_LET_THE_LEVEL_START)]).end
    enemy = game.call(started, f"{GAME}::attachBad", number, *PLACE)
    animations = []
    for animation in _count(enemy.picture["animations"]):
        animated = game.call(enemy, f"{ENEMY}::gotoAndStop", animation)
        sizes = []
        for picture in _count(animated.picture["pictures"]):
            shown = game.call(animated, f"{ENEMY}::sub::gotoAndStop", picture)
            sizes.append((_round(shown.picture["width"]), _round(shown.picture["height"])))
            game.forget(shown)
        animations.append(Animation(sizes))
        game.forget(animated)
    game.forget(enemy)
    return animations


def describe(enemies: Mapping[str, Sequence[Animation]]) -> str:
    lines = [
        "//! Written by `tas/measure_enemies.py`: do not edit.",
        "",
        "/// The width and the height of each picture of an animation.",
        "pub type Sizes = &'static [(f64, f64)];",
    ]
    for name, animations in enemies.items():
        lines += ["", f"pub const {name.upper()}: [Sizes; {len(animations)}] = ["]
        lines += [f"    &[{_describe_sizes(animation.sizes)}]," for animation in animations]
        lines.append("];")
    return "\n".join(lines) + "\n"


def _describe_sizes(sizes: Sequence[Size]) -> str:
    if len(sizes) > 1 and len(set(sizes)) == 1:
        return f"{sizes[0]}; {len(sizes)}"
    return ", ".join(map(str, sizes))


def _count(total: object) -> range:
    return range(1, int(total) + 1) if isinstance(total, float) else range(1, 2)


def _round(length: object) -> float:
    return round(length, 2) if isinstance(length, float) else 0.0


def main(table: Path) -> None:
    run = read_run(ROUTE)
    with RealGame(prepare(run.options), watched=WATCHED) as game:
        enemies = {name: measure(game, number) for name, number in NUMBERS_IN_THE_GAME.items()}
    table.write_text(describe(enemies))
    subprocess.run(["rustfmt", str(table)], check=True)


if __name__ == "__main__":
    main(Path(sys.argv[1]))
