"""Measures every picture of Igor in the real game, for the collisions of the fast game.

Usage: measure_igor.py fast-game/src/igor/sizes.rs

Some pictures contain a smaller animation, which only plays while the game plays. So Igor is measured in action.
"""

import subprocess
import sys
from collections.abc import Mapping, Sequence
from pathlib import Path

from game_files import prepare
from measure_enemies import until_it_repeats
from real_game import Hold, Moment, Picture, RealGame
from scene import GAME, IGOR

type Size = tuple[float, float]
type Sizes = dict[int, list[Size]]
"""By picture, the size at each new frame spent on this picture."""

WATCHED = {
    "width": f"{IGOR}::_width",
    "height": f"{IGOR}::_height",
    "gesture": f"{IGOR}::animId",
    "number": f"{IGOR}::sub::_currentframe",
    "level": f"{GAME}::world::currentId",
}
GESTURES = {
    0: "STANDING",
    1: "WALKING",
    2: "JUMPING",
    3: "FALLING",
    4: "LANDING",
    5: "KNOCKED_IN_THE_AIR",
    6: "KICKING",
    7: "DROPPING_A_BOMB",
    12: "KNOCKED_ON_THE_GROUND",
    13: "GETTING_UP",
}
RUNNING = 16
FRAMES_TO_LET_THE_LEVEL_START = 60
TOP_OF_THE_SCREEN = (30, -200)
LONG_FALL = Hold("", 90)
LONG_RUN = Hold("L", 300)
JUMP_WITH_A_BOMB = (Hold("U", 4), Hold("S", 1), Hold("", 60))
BOMB_ON_THE_GROUND = (Hold("S", 1), Hold("", 60))
KNOCK_IN_CYCLES = 20


def act(game: RealGame) -> list[list[Picture]]:
    """Makes Igor do everything he can do."""
    still = game.play(game.beginning, [Hold("", FRAMES_TO_LET_THE_LEVEL_START)])
    at_the_top = game.call(still.end, f"{IGOR}::moveTo", *TOP_OF_THE_SCREEN)
    scenes: list[tuple[Moment, Sequence[Hold]]] = [
        (still.end, [LONG_RUN]),
        (still.end, JUMP_WITH_A_BOMB),
        (still.end, BOMB_ON_THE_GROUND),
        (still.end, [Hold("U", 1), Hold("", 60)]),
        (at_the_top, [LONG_FALL]),
        (game.call(still.end, f"{IGOR}::knock", KNOCK_IN_CYCLES), [Hold("", 90)]),
        (game.call(at_the_top, f"{IGOR}::knock", KNOCK_IN_CYCLES), [Hold("", 90)]),
    ]
    return [still.pictures, *(game.play(start, holds).pictures for start, holds in scenes)]


def sizes_of(gesture: int, scenes: Sequence[Sequence[Picture]]) -> Sizes:
    sizes: Sizes = {}
    for pictures in scenes:
        for number, seen in _during(gesture, pictures).items():
            if len(seen) > len(sizes.get(number, [])):
                sizes[number] = seen
    return dict(sorted(sizes.items()))


def _during(gesture: int, pictures: Sequence[Picture]) -> Sizes:
    """The first time that Igor makes this gesture."""
    sizes: Sizes = {}
    last = None
    for picture in pictures:
        if picture["gesture"] != gesture:
            if sizes:
                break
            continue
        number = int(picture["number"] or 0)
        seen = sizes.setdefault(number, [])
        if not seen or number == last:
            seen.append((round(float(picture["width"] or 0), 2), round(float(picture["height"] or 0), 2)))
        last = number
    return sizes


def describe(sizes: Mapping[str, Sizes], running: Sizes) -> str:
    lines = [
        "//! Written by `tas/measure_igor.py`: do not edit.",
        "",
        "/// The width and the height of each picture of an animation.",
        "pub type Sizes = &'static [(f64, f64)];",
    ]
    for name, pictures in sizes.items():
        firsts = ", ".join(str(seen[0]) for seen in pictures.values())
        lines += ["", f"pub const {name}: Sizes = &[{firsts}];"]
    lines += ["", "/// For each picture, the sizes that follow each other while it stays on the screen."]
    lines += [f"pub const RUNNING: [Sizes; {len(running)}] = ["]
    lines += [f"    &[{', '.join(map(str, until_it_repeats(seen)))}]," for seen in running.values()]
    return "\n".join([*lines, "];"]) + "\n"


def main(table: Path) -> None:
    with RealGame(prepare(["boost"]), watched=WATCHED) as game:
        scenes = act(game)
    with RealGame(prepare([]), watched=WATCHED) as game:
        scenes += act(game)
    sizes = {name: sizes_of(gesture, scenes) for gesture, name in GESTURES.items()}
    table.parent.mkdir(exist_ok=True)
    table.write_text(describe(sizes, sizes_of(RUNNING, scenes)))
    subprocess.run(["rustfmt", str(table)], check=True)


if __name__ == "__main__":
    main(Path(sys.argv[1]))
