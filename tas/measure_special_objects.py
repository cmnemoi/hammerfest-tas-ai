"""Measures the special objects of the game, for the fast game.

Usage: measure_special_objects.py fast-game/src/special_object/pictures.rs
"""

import re
import subprocess
import sys
from collections.abc import Collection, Mapping, Sequence
from dataclasses import dataclass
from itertools import takewhile
from pathlib import Path

from game_files import FAMILIES_OF_A_COMPLETE_ACCOUNT, prepare
from levels import LEVELS
from measure_enemies import until_it_repeats
from real_game import Hold, Moment, RealGame
from scene import GAME, IGOR

RARITIES = LEVELS.parent / "special_items.xml"
LEVEL_WITH_A_SPECIAL_OBJECT = 20
FRAMES_BEFORE_THE_GAME_STARTS = 60
FRAMES_BEFORE_THE_SPECIAL_OBJECT = 420
CYCLES_OF_SHIELD = 9000
FRAMES_OF_AN_ANIMATION = 90
SPECIAL_OBJECT = f"{GAME}::lists::2::0"
WATCHED = {"width": f"{SPECIAL_OBJECT}::_width", "height": f"{SPECIAL_OBJECT}::_height"}

type Size = tuple[float, float]


@dataclass(frozen=True)
class SpecialObject:
    rarity: int
    sizes: Sequence[Size]


def read_rarities(objects: str, families: Collection[int]) -> dict[int, int]:
    """The rarity of each object of these families, in the order of their numbers."""
    rarities = {}
    for family, members in re.findall(r'<family id="(\d+)"[^>]*>(.*?)</family>', objects, re.DOTALL):
        if int(family) in families:
            found = re.findall(r'<item id="(\d+)" rarity="(\d+)"', members)
            rarities |= {int(number): int(rarity) for number, rarity in found}
    return dict(sorted(rarities.items()))


def describe(objects: Mapping[int, SpecialObject]) -> str:
    rows = [
        f"    Picture {{ number: {number}, rarity: {seen.rarity}, sizes: &[{', '.join(map(str, seen.sizes))}] }},"
        for number, seen in objects.items()
    ]
    return "\n".join(
        [
            "//! Written by `tas/measure_special_objects.py`: do not edit.",
            "",
            "use super::Picture;",
            "",
            "/// In the order of their numbers, as the game draws them.",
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
    rarities = read_rarities(RARITIES.read_text(encoding="utf-8"), FAMILIES_OF_A_COMPLETE_ACCOUNT)
    with RealGame(prepare(["noeffect"]), watched=WATCHED) as game:
        started = game.play(game.beginning, [Hold("", FRAMES_BEFORE_THE_GAME_STARTS)]).end
        arrived = game.call(started, f"{GAME}::goto", LEVEL_WITH_A_SPECIAL_OBJECT)
        protected = game.call(arrived, f"{IGOR}::shield", CYCLES_OF_SHIELD)
        start = game.play(protected, [Hold("", FRAMES_BEFORE_THE_SPECIAL_OBJECT)]).end
        objects = {number: SpecialObject(rarity, measure(number, start, game)) for number, rarity in rarities.items()}
    table.parent.mkdir(exist_ok=True)
    table.write_text(describe(objects))
    subprocess.run(["rustfmt", str(table)], check=True)


if __name__ == "__main__":
    main(Path(sys.argv[1]))
