"""The whole run: the keys of each level, one after the other, from the menu.

As a program, it plays tas/route.json in the real game in one go, without coming back to any moment,
and checks that every level starts where the previous one was left.

Usage: run.py
"""

import json
from collections.abc import Sequence
from dataclasses import dataclass
from pathlib import Path

from real_game import Hold, Picture, RealGame

ROUTE = Path(__file__).with_name("route.json")
LEVEL_LEFT_BY_A_WARP = 0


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


def read_run(file: Path) -> list[LevelRoute]:
    return [
        LevelRoute(part["level"], part["entrance"], tuple(Hold(*hold) for hold in part["holds"]), part["wait"])
        for part in json.loads(file.read_text())
    ]


def write_run(run: Sequence[LevelRoute], file: Path) -> None:
    parts = [
        {
            "level": route.level,
            "wait": route.wait,
            "entrance": route.entrance,
            "holds": [[hold.keys, hold.frames] for hold in route.holds],
        }
        for route in run
    ]
    file.write_text("[\n" + ",\n".join(f"  {json.dumps(part)}" for part in parts) + "\n]\n")


def keys_of_the_run(run: Sequence[LevelRoute]) -> list[Hold]:
    return [hold for route in run for hold in (*route.holds, Hold("", route.wait))]


def first_frames(holds: Sequence[Hold], frames: int) -> list[Hold]:
    first_ones = []
    for hold in holds:
        if frames > 0:
            first_ones.append(Hold(hold.keys, min(hold.frames, frames)))
            frames -= hold.frames
    return first_ones


def check_run(run: Sequence[LevelRoute], pictures: Sequence[Picture]) -> None:
    """The first picture is the one after the first frame of the run."""
    start = 0
    next_levels = [route.level for route in run[1:]] + [run[-1].level + 1]
    for route, next_level in zip(run, next_levels, strict=True):
        exit_frame = start + route.frames
        before, after = pictures[exit_frame - 2], pictures[exit_frame - 1]
        if before["level"] != route.level or after["level"] == route.level:
            raise BrokenRun(f"the run does not leave level {route.level} at frame {exit_frame}")
        if after["level"] != next_level:
            raise BrokenRun(f"level {route.level} leads to level {after['level']:.0f}, not to level {next_level}")
        entered = pictures[exit_frame + route.wait - 1]
        if entered["igor_x"] != after["igor_x"] and route.level != LEVEL_LEFT_BY_A_WARP:
            raise BrokenRun(
                f"Igor left level {route.level} at {after['igor_x']}"
                f" and entered level {entered['level']:.0f} at {entered['igor_x']}"
            )
        start = exit_frame + route.wait


def main() -> None:
    game = "#0::#0::GameManager::SELF::current"
    watched = {"level": f"{game}::world::currentId", "igor_x": f"{game}::lists::4::0::x"}
    run = read_run(ROUTE)
    with RealGame(watched=watched) as real_game:
        pictures = real_game.play(real_game.beginning, keys_of_the_run(run)).pictures
    check_run(run, pictures)
    for route in run:
        print(f"level {route.level}: left after {route.frames} frames, then {route.wait} frames of transition")
    print(f"the real game plays the whole run in one go: {len(pictures)} frames from the menu")


if __name__ == "__main__":
    main()
