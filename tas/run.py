"""The whole run: the keys of each level, one after the other, from the menu."""

import json
from collections.abc import Sequence
from dataclasses import dataclass, replace
from pathlib import Path

from entrance import LEAVES_THROUGH_A_PORTAL, LEAVES_WITH_AN_UMBRELLA
from levels import Level, level_after, level_of
from real_game import Hold, Picture
from scene import IGOR, WATCHED_TO_KNOW_THE_LEVEL

ROUTE = Path(__file__).with_name("route.json")
ROUTE_WITH_OBJECTS = Path(__file__).with_name("route_rng.json")
ROUTE_THROUGH_DIFFILAND = Path(__file__).with_name("route_any.json")
WATCHED_IN_A_RUN = WATCHED_TO_KNOW_THE_LEVEL | {"igor_x": f"{IGOR}::x"}
LEVELS_WHOSE_EXIT_MOVES_IGOR = (0, 101)
WAYS_OUT_THAT_MOVE_IGOR = (LEAVES_THROUGH_A_PORTAL, LEAVES_WITH_AN_UMBRELLA)


class BrokenRun(Exception):
    def __init__(self, reason: str, *, place: int):
        super().__init__(reason)
        self.place = place
        """Of the first level that goes wrong, from 0."""


@dataclass(frozen=True)
class LevelRoute:
    level: Level
    entrance: str
    holds: tuple[Hold, ...]
    wait: int
    """Frames without keys, from the exit to the first frame of the next level."""

    @property
    def frames(self) -> int:
        return sum(hold.frames for hold in self.holds)

    @property
    def duration(self) -> int:
        """In milliseconds."""
        return sum(hold.duration for hold in self.holds)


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
            "holds": [_written(hold) for hold in route.holds],
        }
        for route in run.levels
    ]
    one_level_per_line = ",\n".join(f"    {json.dumps(level)}" for level in levels)
    file.write_text(
        f'{{\n  "options": {json.dumps(run.options)},\n'
        f'  "time_of_the_first_roll": {run.time_of_the_first_roll},\n'
        f'  "levels": [\n{one_level_per_line}\n  ]\n}}\n'
    )


def _written(hold: Hold) -> list[str | int]:
    return [hold.keys, hold.frames] if hold.milliseconds is None else [hold.keys, hold.frames, hold.milliseconds]


def keys_of(levels: Sequence[LevelRoute]) -> list[Hold]:
    return [hold for route in levels for hold in (*route.holds, Hold("", route.wait))]


def frames_until_the_last_exit(levels: Sequence[LevelRoute]) -> int:
    return sum(route.frames + route.wait for route in levels) - levels[-1].wait


def first_frames(holds: Sequence[Hold], frames: int) -> list[Hold]:
    first_ones = []
    for hold in holds:
        if frames > 0:
            first_ones.append(replace(hold, frames=min(hold.frames, frames)))
            frames -= hold.frames
    return first_ones


def _igor_enters_elsewhere_than_he_left(route: LevelRoute) -> bool:
    return route.level in LEVELS_WHOSE_EXIT_MOVES_IGOR or route.entrance.endswith(WAYS_OUT_THAT_MOVE_IGOR)


def check_run(levels: Sequence[LevelRoute], pictures: Sequence[Picture]) -> None:
    """The first picture is the one after the first frame of the run."""
    start = 0
    next_levels = [route.level for route in levels[1:]] + [level_after(levels[-1].level)]
    for place, (route, next_level) in enumerate(zip(levels, next_levels, strict=True)):
        exit_frame = start + route.frames
        before, after = pictures[exit_frame - 2], pictures[exit_frame - 1]
        if level_of(before) != route.level or level_of(after) == route.level:
            raise BrokenRun(f"the run does not leave level {route.level} at frame {exit_frame}", place=place)
        if level_of(after) != next_level:
            raise BrokenRun(
                f"level {route.level} leads to level {level_of(after)}, not to level {next_level}", place=place
            )
        entered = pictures[exit_frame + route.wait - 1]
        if entered["igor_x"] != after["igor_x"] and not _igor_enters_elsewhere_than_he_left(route):
            raise BrokenRun(
                f"Igor left level {route.level} at {after['igor_x']}"
                f" and entered level {level_of(entered)} at {entered['igor_x']}",
                place=place,
            )
        start = exit_frame + route.wait


def tell_run(run: Run, pictures: Sequence[Picture]) -> None:
    """A run that does not go well raises BrokenRun."""
    check_run(run.levels, pictures)
    for route in run.levels:
        print(f"level {route.level}: left after {route.frames} frames, then {route.wait} frames of transition")
    print(f"the real game plays the whole run in one go: {len(pictures)} frames from the menu")
