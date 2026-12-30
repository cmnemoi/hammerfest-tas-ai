"""Records random games of a level in the real game, to compare the fast game with them.

Usage: record_scenes.py LEVEL GAMES OUTPUT_FOLDER [classic|black|blue|green]

The last word is the kind of bombs that Igor has from the beginning, as if a ray had given them.
"""

import json
import random
import sys
from collections.abc import Iterator, Sequence
from pathlib import Path

from entrance import describe_entrance, find_entrance
from real_game import Continuation, Hold, Moment, RealGame
from scene import GAME, IGOR, WATCHED, describe

ROUTE = Path(__file__).parent / "route.json"
FIRST_LEVEL_REACHED = 10
FRAMES_IN_A_SCENE = 260
LONGEST_TRANSITION = 80
JUST_ABOVE_THE_BOTTOM = 390
ENTRY_COLUMNS = range(20, 390, 10)
MOVES = ["L", "R", "LU", "RU", "LS", "RS", "S", "D", "LUS", "RUS", "U", ""]
FRAMES_OF_A_MOVE = [1, 2, 3, 5, 9, 17, 30]
FRAMES_BEFORE_THE_JUMP = range(1, 40)
SPARKLES_TO_CHANGE_THE_DICE = range(1, 8)
SPARKLE_KIND = 1
BOMBS = {"classic": 1, "black": 2, "blue": 3, "green": 4}


def holds_of_the_route(level: int) -> list[Hold]:
    part = next(part for part in json.loads(ROUTE.read_text()) if part["level"] == level)
    return [Hold(keys, frames) for keys, frames in part["holds"]]


def enter_level_10(game: RealGame) -> tuple[Moment, str]:
    route = holds_of_the_route(0)
    played = game.play(game.beginning, route)
    entrance = find_entrance(played.pictures, level=FIRST_LEVEL_REACHED)
    if entrance.frames_before_the_level != len(played.pictures) - 1:
        raise ValueError("the route of level 0 must end on the first frame of level 10")
    return played.end, describe_entrance(entrance)


def enter_another_level(game: RealGame, start: Moment, level: int, dice: random.Random) -> tuple[Moment, str]:
    """Jumps to a level from level 10, at a random place and with random dice."""
    walking = Hold(dice.choice("LR"), dice.choice(FRAMES_BEFORE_THE_JUMP))
    before = game.play(start, [walking]).end
    for _ in range(dice.choice(SPARKLES_TO_CHANGE_THE_DICE)):
        count = dice.choice(SPARKLES_TO_CHANGE_THE_DICE)
        before = game.call(before, f"{GAME}::fxMan::inGameParticles", SPARKLE_KIND, 200, 200, count)
    moved = game.call(before, f"{IGOR}::moveTo", dice.choice(ENTRY_COLUMNS), JUST_ABOVE_THE_BOTTOM)
    arrived = game.call(moved, f"{GAME}::goto", level)
    pictures = [arrived.picture, *game.play(arrived, [Hold("", LONGEST_TRANSITION)]).pictures]
    entrance = find_entrance(pictures, level=level)
    return game.play(arrived, [Hold("", entrance.frames_before_the_level)]).end, describe_entrance(entrance)


def random_holds(dice: random.Random) -> Iterator[Hold]:
    left = FRAMES_IN_A_SCENE
    while left > 0:
        hold = Hold(dice.choice(MOVES), min(left, dice.choice(FRAMES_OF_A_MOVE)))
        left -= hold.frames
        yield hold


def keys_of(holds: Sequence[Hold]) -> list[str]:
    return [hold.keys for hold in holds for _ in range(hold.frames)]


def give_bombs(game: RealGame, start: Moment, kind: str) -> Moment:
    return game.call(start, f"{IGOR}::changeWeapon", BOMBS[kind])


def record(level: int, games: int, folder: Path, bombs: str) -> None:
    folder.mkdir(parents=True, exist_ok=True)
    with RealGame(watched=WATCHED) as game:
        level_10, entrance_of_level_10 = enter_level_10(game)
        starts, scripts = [], []
        for number in range(games):
            dice = random.Random(f"{level} {number}" if bombs == "classic" else f"{level} {number} {bombs}")
            if level == FIRST_LEVEL_REACHED:
                moment, entrance = level_10, entrance_of_level_10
            else:
                moment, entrance = enter_another_level(game, level_10, level, dice)
            starts.append((give_bombs(game, moment, bombs), f"{entrance} bombs {bombs}"))
            scripts.append(list(random_holds(dice)))
        scenes = [Continuation(moment, holds) for (moment, _), holds in zip(starts, scripts, strict=True)]
        for number, played in enumerate(game.play_all(scenes)):
            moment, entrance = starts[number]
            lines = describe([moment.picture, *played.pictures], keys=["", *keys_of(scripts[number])], level=level)
            (folder / f"level_{level}_{bombs}_{number:02}.txt").write_text("\n".join([entrance, *lines]) + "\n")


if __name__ == "__main__":
    record(
        level=int(sys.argv[1]), games=int(sys.argv[2]), folder=Path(sys.argv[3]), bombs=(sys.argv[4:] or ["classic"])[0]
    )
