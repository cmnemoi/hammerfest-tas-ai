"""Records random games of the order 15.11.1 in the real game, to compare the fast game with them.

Usage: record_order_scenes.py GAMES OUTPUT_FOLDER [--bombs classic|black|blue|green] [--frames FRAMES]

Igor has these bombs from the beginning, as if the ray had given them.
"""

import argparse
import random
from collections.abc import Sequence
from pathlib import Path

from entrance import find_entrance
from game_files import DERNIERS_ORDRES, prepare
from order import LEVEL, OPTIONS, ROOM_BEFORE_THE_ORDER, WAY_TO_THE_ROOM_BEFORE, describe_entrance_of_the_order
from real_game import Continuation, Hold, Moment, RealGame
from record_scenes import (
    BOMBS,
    ENTRY_COLUMNS,
    FRAMES_IN_A_SCENE,
    SPARKLE_KIND,
    SPARKLES_TO_CHANGE_THE_DICE,
    give_bombs,
    keys_at_each_frame,
    random_holds,
)
from scene import GAME, IGOR, WATCHED, describe

JUST_ABOVE_THE_BOTTOM = 540
LONGEST_TRANSITION = 90
GAMES_AT_ONCE = 6


def enter_the_order(game: RealGame, room_before: Moment, dice: random.Random) -> tuple[Moment, str]:
    """Falls into the order at a random place, with random dice."""
    before = room_before
    for _ in range(dice.choice(SPARKLES_TO_CHANGE_THE_DICE)):
        count = dice.choice(SPARKLES_TO_CHANGE_THE_DICE)
        before = game.call(before, f"{GAME}::fxMan::inGameParticles", SPARKLE_KIND, 200, 200, count)
    above_the_exit = game.call(before, f"{IGOR}::moveTo", dice.choice(ENTRY_COLUMNS), JUST_ABOVE_THE_BOTTOM)
    pictures = game.play(above_the_exit, [Hold("", LONGEST_TRANSITION)]).pictures
    entrance = find_entrance([above_the_exit.picture, *pictures], level=LEVEL)
    arrived = game.play(above_the_exit, [Hold("", entrance.frames_before_the_level)]).end
    return arrived, describe_entrance_of_the_order(entrance)


def record(numbers: Sequence[int], folder: Path, bombs: str, frames: int) -> None:
    with RealGame(prepare(OPTIONS, DERNIERS_ORDRES), watched=WATCHED) as game:
        room_before = game.play(game.beginning, WAY_TO_THE_ROOM_BEFORE).end
        if room_before.picture["level"] != ROOM_BEFORE_THE_ORDER:
            raise ValueError("the way does not lead to the room before the order")
        starts, scripts = [], []
        for number in numbers:
            dice = random.Random(f"{number} {bombs}")
            moment, entrance = enter_the_order(game, room_before, dice)
            starts.append((give_bombs(game, moment, bombs), f"{entrance} bombs {bombs}"))
            scripts.append(list(random_holds(dice, frames=frames)))
        scenes = [Continuation(moment, holds) for (moment, _), holds in zip(starts, scripts, strict=True)]
        for number, (moment, entrance), holds, played in zip(
            numbers, starts, scripts, game.play_all(scenes), strict=True
        ):
            pictures = [moment.picture, *played.pictures]
            lines = describe(pictures, keys=["", *keys_at_each_frame(holds)], level=LEVEL)
            (folder / f"order_{bombs}_{number:02}.txt").write_text("\n".join([entrance, *lines]) + "\n")


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("games", type=int)
    parser.add_argument("folder", type=Path)
    parser.add_argument("--bombs", choices=BOMBS, default="classic")
    parser.add_argument("--frames", type=int, default=FRAMES_IN_A_SCENE)
    chosen = parser.parse_args()
    chosen.folder.mkdir(parents=True, exist_ok=True)
    for first in range(0, chosen.games, GAMES_AT_ONCE):
        numbers = range(first, min(first + GAMES_AT_ONCE, chosen.games))
        record(numbers, chosen.folder, chosen.bombs, chosen.frames)


if __name__ == "__main__":
    main()
