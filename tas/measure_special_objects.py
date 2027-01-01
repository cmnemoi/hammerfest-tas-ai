"""Measures the special objects of the game, for the fast game.

Usage: measure_special_objects.py fast-game/src/special_object/pictures.rs
"""

import re
import subprocess
import sys
from collections.abc import Collection, Mapping, Sequence
from itertools import takewhile
from pathlib import Path

from game_files import FAMILIES_OF_A_COMPLETE_ACCOUNT, prepare
from levels import LEVELS
from measure_enemies import until_it_repeats
from real_game import Hold, Moment, RealGame
from scene import GAME, IGOR

OBJECTS = LEVELS.parent / "special_items.xml"
LEVEL_WITH_A_SPECIAL_OBJECT = 20
FRAMES_BEFORE_THE_GAME_STARTS = 60
FRAMES_BEFORE_THE_SPECIAL_OBJECT = 420
CYCLES_OF_SHIELD = 9000
FRAMES_OF_AN_ANIMATION = 90
SPECIAL_OBJECT = f"{GAME}::lists::2::0"
WATCHED = {"width": f"{SPECIAL_OBJECT}::_width", "height": f"{SPECIAL_OBJECT}::_height"}

type Size = tuple[float, float]


def read_numbers(objects: str, families: Collection[int]) -> list[int]:
    """Of each object of these families, in their order."""
    numbers: set[int] = set()
    for family, members in re.findall(r'<family id="(\d+)"[^>]*>(.*?)</family>', objects, re.DOTALL):
        if int(family) in families:
            numbers |= set(map(int, re.findall(r'<item id="(\d+)"', members)))
    return sorted(numbers)


def describe(sizes: Mapping[int, Sequence[Size]]) -> str:
    rows = [
        f"    Picture {{ number: {number}, sizes: &[{', '.join(map(str, sizes_of_it))}] }},"
        for number, sizes_of_it in sizes.items()
    ]
    return "\n".join(
        [
            "//! Written by `tas/measure_special_objects.py`: do not edit.",
            "",
            "use super::Picture;",
            "",
            "/// In the order of their numbers.",
            "pub const PICTURES: &[Picture] = &[",
            *rows,
            "];",
            "",
        ]
    )


def measure(number: int, start: Moment, game: RealGame) -> Sequence[Size]:
    shown = game.call(start, f"{SPECIAL_OBJECT}::gotoAndStop", number + 1)
    pictures = [shown.picture, *game.play(shown, [Hold("", FRAMES_OF_AN_ANIMATION)]).pictures]
    still_there = takewhile(lambda picture: picture["width"] is not None, pictures)
    sizes = [(round(float(seen["width"] or 0), 2), round(float(seen["height"] or 0), 2)) for seen in still_there]
    game.forget(shown)
    return until_it_repeats(sizes)


def main(table: Path) -> None:
    numbers = read_numbers(OBJECTS.read_text(encoding="utf-8"), FAMILIES_OF_A_COMPLETE_ACCOUNT)
    with RealGame(prepare(["noeffect"]), watched=WATCHED) as game:
        started = game.play(game.beginning, [Hold("", FRAMES_BEFORE_THE_GAME_STARTS)]).end
        arrived = game.call(started, f"{GAME}::goto", LEVEL_WITH_A_SPECIAL_OBJECT)
        protected = game.call(arrived, f"{IGOR}::shield", CYCLES_OF_SHIELD)
        start = game.play(protected, [Hold("", FRAMES_BEFORE_THE_SPECIAL_OBJECT)]).end
        sizes = {number: measure(number, start, game) for number in numbers}
    table.parent.mkdir(exist_ok=True)
    table.write_text(describe(sizes))
    subprocess.run(["rustfmt", str(table)], check=True)


if __name__ == "__main__":
    main(Path(sys.argv[1]))
