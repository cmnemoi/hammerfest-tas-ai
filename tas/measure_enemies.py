"""Measures every picture of every enemy in the real game, for the collisions of the fast game.

Usage: measure_enemies.py fast-game/src/enemy/look/sizes.rs
"""

import subprocess
import sys
from collections.abc import Collection, Mapping, Sequence
from dataclasses import dataclass
from itertools import dropwhile, takewhile
from pathlib import Path

from game_files import prepare
from real_game import Hold, Picture, RealGame, Value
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
    "gesture": f"{ENEMY}::animId",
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
    "crawler": 14,
    "kiwi": 18,
    "peeled_lychee": 19,
    "raspberry": 20,
}

LYCHEE = 17
GESTURES_OF_A_LYCHEE = {"walking, angry or not": (0, 1), "in the air": (8,), "knocked": (3,)}
KNOCK_IN_CYCLES = 120
FRAMES_OF_A_KNOCK = 150
FRAMES_OF_A_WALK = 60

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
            sizes.append(_size(shown.picture))
            game.forget(shown)
        animations.append(Animation(sizes))
        game.forget(animated)
    game.forget(enemy)
    return animations


def measure_lychee(game: RealGame) -> list[Animation]:
    """The pictures of a lychee follow each other on their own: nothing can stop on one of them."""
    started = game.play(game.beginning, [Hold("", FRAMES_TO_LET_THE_LEVEL_START)]).end
    appeared = game.call(started, f"{GAME}::attachBad", LYCHEE, *PLACE)
    walking = game.play(appeared, [Hold("", FRAMES_OF_A_WALK)])
    knocked = game.call(walking.end, f"{ENEMY}::knock", KNOCK_IN_CYCLES)
    frames = [
        *(appeared.picture, *walking.pictures),
        *game.play(knocked, [Hold("", FRAMES_OF_A_KNOCK)]).pictures,
    ]
    return [Animation(until_it_repeats(_sizes_during(gestures, frames))) for gestures in GESTURES_OF_A_LYCHEE.values()]


def _sizes_during(gestures: Collection[Value], frames: Sequence[Picture]) -> list[Size]:
    """The first time that the enemy makes these gestures."""
    from_the_start = dropwhile(lambda frame: frame["gesture"] not in gestures, frames)
    return [_size(frame) for frame in takewhile(lambda frame: frame["gesture"] in gestures, from_the_start)]


def until_it_repeats(sizes: Sequence[Size]) -> Sequence[Size]:
    loops = (sizes[:length] for length in range(1, len(sizes)) if sizes[length:] == sizes[:-length])
    return next(loops, sizes)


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


def _size(picture: Picture) -> Size:
    return _round(picture["width"]), _round(picture["height"])


def _count(total: object) -> range:
    return range(1, int(total) + 1) if isinstance(total, float) else range(1, 2)


def _round(length: object) -> float:
    return round(length, 2) if isinstance(length, float) else 0.0


def main(table: Path) -> None:
    run = read_run(ROUTE)
    with RealGame(prepare(run.options), watched=WATCHED) as game:
        enemies = {name: measure(game, number) for name, number in NUMBERS_IN_THE_GAME.items()}
        enemies["lychee"] = measure_lychee(game)
    table.write_text(describe(enemies))
    subprocess.run(["rustfmt", str(table)], check=True)


if __name__ == "__main__":
    main(Path(sys.argv[1]))
