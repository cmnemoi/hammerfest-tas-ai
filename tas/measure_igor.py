"""Measures every picture of Igor in the real game, for the collisions of the fast game.

Usage: measure_igor.py fast-game/src/igor/sizes.rs

Some pictures contain a smaller animation, which only plays while the game plays. So Igor is measured in action.
His head is not the same in every game, and changes the size of his pictures.
"""

import subprocess
import sys
from collections.abc import Mapping, Sequence
from dataclasses import dataclass
from pathlib import Path

from game_files import CITADELLE_DU_JUGEMENT, GROTTE_DES_HEROS, HAMMERFEST_DELUXE, Contree, prepare
from measure_enemies import until_it_repeats
from real_game import Hold, Moment, Picture, RealGame
from scene import GAME, IGOR

type Size = tuple[float, float]
type Sizes = dict[int, list[Size]]
"""By picture, the size at each new frame spent on this picture."""


@dataclass(frozen=True)
class Pictures:
    sizes: Mapping[str, Sizes]
    """By gesture."""
    running: Sizes


WATCHED = {
    "width": f"{IGOR}::_width",
    "height": f"{IGOR}::_height",
    "gesture": f"{IGOR}::animId",
    "number": f"{IGOR}::sub::_currentframe",
    "level": f"{GAME}::world::currentId",
    "head": f"{IGOR}::head",
}
A_GAME_FOR_EACH_HEAD = (CITADELLE_DU_JUGEMENT, HAMMERFEST_DELUXE, GROTTE_DES_HEROS)
GESTURES = {
    0: "standing",
    1: "walking",
    2: "jumping",
    3: "falling",
    4: "landing",
    5: "knocked_in_the_air",
    6: "kicking",
    7: "dropping_a_bomb",
    12: "knocked_on_the_ground",
    13: "getting_up",
}
RUNNING = 16
PICTURES_OF_A_RUN = 6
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


def measure(contree: Contree) -> tuple[int, Pictures]:
    """The number of the head that Igor wears in this game, and the size of each of his pictures with it."""
    scenes: list[list[Picture]] = []
    for options in (["boost"], []):
        with RealGame(prepare(options, contree), watched=WATCHED) as game:
            scenes += act(game)
    sizes = {name: sizes_of(gesture, scenes) for gesture, name in GESTURES.items()}
    return int(scenes[0][-1]["head"] or 0), Pictures(sizes, running=sizes_of(RUNNING, scenes))


def describe(heads: Mapping[int, Pictures]) -> str:
    lines = [
        "//! Written by `tas/measure_igor.py`: do not edit.",
        "",
        "/// The width and the height of each picture of an animation.",
        "pub type Sizes = &'static [(f64, f64)];",
        "",
        "#[derive(Debug)]",
        "pub struct Pictures {",
        *(f"    pub {name}: Sizes," for name in GESTURES.values()),
        "    /// For each picture, the sizes that follow each other while it stays on the screen.",
        f"    pub running: [Sizes; {PICTURES_OF_A_RUN}],",
        "}",
    ]
    for head, pictures in sorted(heads.items()):
        lines += ["", f"pub const WITH_HEAD_{head}: Pictures = Pictures {{"]
        for name, sizes in pictures.sizes.items():
            firsts = ", ".join(str(seen[0]) for seen in sizes.values())
            lines.append(f"    {name}: &[{firsts}],")
        lines.append("    running: [")
        lines += [f"        &[{', '.join(map(str, until_it_repeats(seen)))}]," for seen in pictures.running.values()]
        lines += ["    ],", "};"]
    return "\n".join(lines) + "\n"


def main(table: Path) -> None:
    table.write_text(describe(dict(map(measure, A_GAME_FOR_EACH_HEAD))))
    subprocess.run(["rustfmt", str(table)], check=True)


if __name__ == "__main__":
    main(Path(sys.argv[1]))
