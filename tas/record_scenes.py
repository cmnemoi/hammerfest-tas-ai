"""Records games of a level in the real game, to compare the fast game with them.

Usage: record_scenes.py LEVEL GAMES OUTPUT_FOLDER [--bombs classic|black|blue|green|red] [--options nightmare,boost,noeffect]
                        [--superplay grotte_des_heros]
                        [--routes-of FIND_ROUTES] [--rest FRAMES] [--frames FRAMES] [--shield CYCLES]
                        [--letters CRISTA]

Igor has these bombs from the beginning, as if a ray had given them. He plays at random, or
along the quickest route that a build of find_routes knows: much more happens then.
"""

import argparse
import random
import re
from collections.abc import Iterator, Sequence
from concurrent.futures import ThreadPoolExecutor
from dataclasses import replace
from functools import partial
from pathlib import Path

from chain import EntranceDescription, Route, find_routes_with_the_fast_game
from entrance import describe_entrance, find_entrance
from game_files import HAMMERFEST_DELUXE, prepare
from levels import Level, is_in_another_dimension, place_in_the_game, read_level
from real_game import Continuation, Hold, Moment, RealGame
from run import ROUTE, keys_of, read_run
from scene import GAME, IGOR, LETTERS, WATCHED, describe
from superplay import Superplay
from superplays import SUPERPLAYS

SEARCHES_AT_THE_SAME_TIME = 2
LEVEL_REACHED_BY_THE_WARP = 10
FRAMES_TO_LET_LEVEL_0_START = 60
FRAMES_IN_A_SCENE = 260
FRAMES_BEFORE_IGOR_GETS_BORED = 172
LONGEST_TRANSITION = 80
JUST_ABOVE_THE_BOTTOM = 390
ENTRY_COLUMNS = range(20, 390, 10)
MOVES = ["L", "R", "LU", "RU", "LS", "RS", "S", "D", "LUS", "RUS", "U", ""]
FRAMES_OF_A_MOVE = [1, 2, 3, 5, 9, 17, 30]
FRAMES_BEFORE_THE_JUMP = range(1, 40)
SPARKLES_TO_CHANGE_THE_DICE = range(1, 8)
SPARKLE_KIND = 1
WITHOUT_A_TWIN_PORTAL = -1
BOMBS = {"classic": 1, "black": 2, "blue": 3, "green": 4, "red": 5}


def enter_level_10(game: RealGame, options: Sequence[str]) -> tuple[Moment, str]:
    """Takes the warp of level 0, which only the route of the run knows how to do."""
    run = read_run(ROUTE)
    if set(options) != set(run.options):
        raise ValueError(f"the run only knows how to reach level 10 with the options {', '.join(run.options)}")
    level_0 = run.levels[:1]
    return game.play(game.beginning, keys_of(level_0)).end, run.levels[1].entrance


def enter_another_level(
    game: RealGame, start: Moment, level: Level, dice: random.Random, describe_entrance: EntranceDescription
) -> tuple[Moment, str]:
    """Jumps to a level from level 0, at a random place and with random dice."""
    walking = Hold(dice.choice("LR"), dice.choice(FRAMES_BEFORE_THE_JUMP))
    before = game.play(start, [walking]).end
    for _ in range(dice.choice(SPARKLES_TO_CHANGE_THE_DICE)):
        count = dice.choice(SPARKLES_TO_CHANGE_THE_DICE)
        before = game.call(before, f"{GAME}::fxMan::inGameParticles", SPARKLE_KIND, 200, 200, count)
    moved = game.call(before, f"{IGOR}::moveTo", dice.choice(ENTRY_COLUMNS), JUST_ABOVE_THE_BOTTOM)
    arrived = _send(moved, level, game)
    pictures = [arrived.picture, *game.play(arrived, [Hold("", LONGEST_TRANSITION)]).pictures]
    entrance = replace(find_entrance(pictures, level=level), is_through_a_portal=is_in_another_dimension(level))
    return game.play(arrived, [Hold("", entrance.frames_before_the_level)]).end, describe_entrance(entrance)


def _send(start: Moment, level: Level, game: RealGame) -> Moment:
    dimension, number = place_in_the_game(level)
    if not is_in_another_dimension(level):
        return game.call(start, f"{GAME}::goto", number)
    return game.call(start, f"{GAME}::switchDimensionById", dimension, number, WITHOUT_A_TWIN_PORTAL)


def random_holds(dice: random.Random, frames_of_rest: int = 0, frames: int = FRAMES_IN_A_SCENE) -> Iterator[Hold]:
    for _ in range(frames_of_rest // FRAMES_BEFORE_IGOR_GETS_BORED):
        yield from (Hold("U", 1), Hold("", FRAMES_BEFORE_IGOR_GETS_BORED - 1))
    left = frames
    while left > 0:
        hold = Hold(dice.choice(MOVES), min(left, dice.choice(FRAMES_OF_A_MOVE)))
        left -= hold.frames
        yield hold


def quickest_routes(level: Level, entrances: Sequence[str], program: Path) -> list[Route | None]:
    """Some entrances have no known route."""
    find_routes = find_routes_with_the_fast_game(rounds=1, program=program)
    with ThreadPoolExecutor(SEARCHES_AT_THE_SAME_TIME) as searches:
        return [
            routes[0] if routes else None
            for routes in searches.map(lambda entrance: find_routes(level, entrance), entrances)
        ]


def without_the_first_frame(route: Route) -> list[Hold]:
    """A scene starts when the first frame of the level is over: Igor was above the screen, where he obeys no key."""
    first, *others = route
    return [Hold(first.keys, first.frames - 1), *others] if first.frames > 1 else others


def keys_at_each_frame(holds: Sequence[Hold]) -> list[str]:
    return [hold.keys for hold in holds for _ in range(hold.frames)]


def give_bombs(game: RealGame, start: Moment, kind: str) -> Moment:
    return game.call(start, f"{IGOR}::changeWeapon", BOMBS[kind])


def give_a_shield(game: RealGame, start: Moment, entrance: str, cycles: float) -> tuple[Moment, str]:
    """Igor lives longer: more happens."""
    if not cycles:
        return start, entrance
    return game.call(start, f"{IGOR}::shield", cycles), re.sub(r"shield \S+", f"shield {cycles}", entrance)


def give_letters(game: RealGame, start: Moment, entrance: str, letters: str) -> tuple[Moment, str]:
    """As if Igor had collected them in the levels before."""
    if not letters:
        return start, entrance
    for letter in letters:
        start = game.call(start, f"{IGOR}::getExtend", LETTERS.index(letter))
    return start, f"{entrance} collected {letters}"


def record(
    level: Level,
    games: int,
    folder: Path,
    bombs: str,
    options: Sequence[str],
    find_routes: Path | None,
    frames_of_rest: int,
    frames_at_random: int,
    cycles_of_shield: float,
    superplay: Superplay | None,
    letters: str,
) -> None:
    folder.mkdir(parents=True, exist_ok=True)
    contree = superplay.contree if superplay else HAMMERFEST_DELUXE
    describe_arrival = partial(superplay.describe_entrance if superplay else describe_entrance, options=options)
    with RealGame(prepare(options, contree), watched=WATCHED) as game:
        level_0 = game.play(game.beginning, [Hold("", FRAMES_TO_LET_LEVEL_0_START)]).end
        starts, scripts = [], []
        for number in range(games):
            dice = random.Random(f"{level} {number}" if bombs == "classic" else f"{level} {number} {bombs}")
            if level == LEVEL_REACHED_BY_THE_WARP and not superplay:
                moment, entrance = enter_level_10(game, options)
            else:
                moment, entrance = enter_another_level(game, level_0, level, dice, describe_arrival)
            moment, entrance = give_a_shield(game, moment, entrance, cycles_of_shield)
            moment, entrance = give_letters(game, moment, entrance, letters)
            starts.append((give_bombs(game, moment, bombs), f"{entrance} bombs {bombs}"))
            scripts.append(list(random_holds(dice, frames_of_rest, frames_at_random)))
        if find_routes:
            routes = quickest_routes(level, [entrance for _, entrance in starts], find_routes)
            starts = [start for start, route in zip(starts, routes, strict=True) if route]
            scripts = [without_the_first_frame(route) for route in routes if route]
        scenes = [Continuation(moment, holds) for (moment, _), holds in zip(starts, scripts, strict=True)]
        for number, played in enumerate(game.play_all(scenes)):
            moment, entrance = starts[number]
            lines = describe(
                [moment.picture, *played.pictures], keys=["", *keys_at_each_frame(scripts[number])], level=level
            )
            shield = ["shielded"] if cycles_of_shield else []
            player = ["skilled"] if find_routes else [f"rest{frames_of_rest}"] if frames_of_rest else []
            collected = [letters] if letters else []
            name = "_".join(
                [
                    superplay.route.stem if superplay else "level",
                    str(level),
                    bombs,
                    *options,
                    *shield,
                    *player,
                    *collected,
                    f"{number:02}",
                ]
            )
            (folder / f"{name}.txt").write_text("\n".join([entrance, *lines]) + "\n")


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("level", type=read_level)
    parser.add_argument("games", type=int)
    parser.add_argument("folder", type=Path)
    parser.add_argument("--bombs", choices=BOMBS, default="classic")
    parser.add_argument("--options", default="", help="separated by commas")
    parser.add_argument("--superplay", choices=SUPERPLAYS, help="the level belongs to this contrée of the players")
    parser.add_argument("--rest", type=int, default=0, metavar="FRAMES", help="almost do nothing first")
    parser.add_argument("--frames", type=int, default=FRAMES_IN_A_SCENE, help="how long he then plays at random")
    parser.add_argument("--shield", type=float, default=0.0, metavar="CYCLES")
    parser.add_argument("--letters", default="", help="of the word CRISTAL, in its order")
    parser.add_argument("--routes-of", type=Path, metavar="FIND_ROUTES")
    chosen = parser.parse_args()
    options = [option for option in chosen.options.split(",") if option]
    record(
        chosen.level,
        chosen.games,
        chosen.folder,
        chosen.bombs,
        options,
        chosen.routes_of,
        frames_of_rest=chosen.rest,
        frames_at_random=chosen.frames,
        cycles_of_shield=chosen.shield,
        superplay=SUPERPLAYS.get(chosen.superplay),
        letters=chosen.letters,
    )


if __name__ == "__main__":
    main()
