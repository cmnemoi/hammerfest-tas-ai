"""The whole run: the keys of each level, one after the other, from the menu.

As a program, it plays tas/route.json in the real game in one go, without coming back to any moment,
and checks that every level starts where the previous one was left.

Usage: run.py
"""

import json
from collections.abc import Sequence
from dataclasses import dataclass
from pathlib import Path

from game_files import prepare
from real_game import Hold, Picture, RealGame, Value

ROUTE = Path(__file__).with_name("route.json")
LAST_LEVEL = 103
LEVELS_WHOSE_EXIT_MOVES_IGOR = (0, 101)


class BrokenRun(Exception):
    pass


@dataclass(frozen=True)
class LevelRoute:
    level: int
    entrance: str
    holds: tuple[Hold, ...]
    wait: int
    """Frames without keys, from the exit to the first frame of the next level."""

    @property
    def frames(self) -> int:
        return sum(hold.frames for hold in self.holds)


@dataclass(frozen=True)
class Run:
    options: tuple[str, ...]
    """The options of the game, chosen before the run: nightmare, boost, noeffect..."""
    time_of_the_first_roll: int
    """In microseconds since 1970. It is the seed of the dice: with another one, the keys lead elsewhere."""
    levels: tuple[LevelRoute, ...]


def read_run(file: Path) -> Run:
    content = json.loads(file.read_text())
    levels = [
        LevelRoute(part["level"], part["entrance"], tuple(Hold(*hold) for hold in part["holds"]), part["wait"])
        for part in content["levels"]
    ]
    return Run(tuple(content["options"]), content["time_of_the_first_roll"], tuple(levels))


def write_run(run: Run, file: Path) -> None:
    levels = [
        {
            "level": route.level,
            "wait": route.wait,
            "entrance": route.entrance,
            "holds": [[hold.keys, hold.frames] for hold in route.holds],
        }
        for route in run.levels
    ]
    one_level_per_line = ",\n".join(f"    {json.dumps(level)}" for level in levels)
    file.write_text(
        f'{{\n  "options": {json.dumps(run.options)},\n'
        f'  "time_of_the_first_roll": {run.time_of_the_first_roll},\n'
        f'  "levels": [\n{one_level_per_line}\n  ]\n}}\n'
    )


def keys_of(levels: Sequence[LevelRoute]) -> list[Hold]:
    return [hold for route in levels for hold in (*route.holds, Hold("", route.wait))]


def first_frames(holds: Sequence[Hold], frames: int) -> list[Hold]:
    first_ones = []
    for hold in holds:
        if frames > 0:
            first_ones.append(Hold(hold.keys, min(hold.frames, frames)))
            frames -= hold.frames
    return first_ones


def level_of(picture: Picture) -> Value:
    """No level follows the last one: Igor takes its elevator, then the credits come."""
    return LAST_LEVEL + 1 if picture.get("cycles_before_the_credits") else picture["level"]


def check_run(levels: Sequence[LevelRoute], pictures: Sequence[Picture]) -> None:
    """The first picture is the one after the first frame of the run."""
    start = 0
    next_levels = [route.level for route in levels[1:]] + [levels[-1].level + 1]
    for route, next_level in zip(levels, next_levels, strict=True):
        exit_frame = start + route.frames
        before, after = pictures[exit_frame - 2], pictures[exit_frame - 1]
        if level_of(before) != route.level or level_of(after) == route.level:
            raise BrokenRun(f"the run does not leave level {route.level} at frame {exit_frame}")
        if level_of(after) != next_level:
            raise BrokenRun(f"level {route.level} leads to level {level_of(after):.0f}, not to level {next_level}")
        entered = pictures[exit_frame + route.wait - 1]
        if entered["igor_x"] != after["igor_x"] and route.level not in LEVELS_WHOSE_EXIT_MOVES_IGOR:
            raise BrokenRun(
                f"Igor left level {route.level} at {after['igor_x']}"
                f" and entered level {entered['level']:.0f} at {entered['igor_x']}"
            )
        start = exit_frame + route.wait


def main() -> None:
    game = "#0::#0::GameManager::SELF::current"
    watched = {"level": f"{game}::world::currentId", "igor_x": f"{game}::lists::4::0::x"}
    watched |= {"cycles_before_the_credits": f"{game}::endModeTimer"}
    run = read_run(ROUTE)
    with RealGame(
        prepare(run.options), watched=watched, time_of_the_first_roll=run.time_of_the_first_roll
    ) as real_game:
        pictures = real_game.play(real_game.beginning, keys_of(run.levels)).pictures
    check_run(run.levels, pictures)
    for route in run.levels:
        print(f"level {route.level}: left after {route.frames} frames, then {route.wait} frames of transition")
    print(f"the real game plays the whole run in one go: {len(pictures)} frames from the menu")


if __name__ == "__main__":
    main()
