"""Checks the plans of analysis/plans, always with the same answer.

Without --follow, it only reads them: is their shape right, and could they work in their level? With
--follow, it also plays the routes of tas/route.json in the fast game, and tells when each step of a
plan is reached.

Usage: check_plans.py [--follow]
"""

import json
import subprocess
import sys
from collections.abc import Sequence
from dataclasses import dataclass
from pathlib import Path
from xml.etree import ElementTree

from plan import LAST_ROW, Plan, PlanError, WhatHappens, WhatTheLevelHas, find_mistakes, read_plan

ROOT = Path(__file__).resolve().parents[1]
PLANS = ROOT / "analysis/plans"
ROUTES = ROOT / "tas/route.json"
LEVELS = ROOT / "hammerfest-tas/games/hammerfest-deluxe/src/levels/adventure"
FOLLOW_ROUTE = ROOT / "fast-game/target/release/follow_route"
BOMBS_OF_THE_RAYS = {"noir": "black", "bleu": "blue", "vert": "green"}
CELL = 20


class NoSuchLevel(Exception):
    pass


@dataclass(frozen=True)
class FollowedRoute:
    frames: Sequence[WhatHappens]
    outcome: str


def level_file(level: int) -> Path:
    return LEVELS / f"level{level:03}.lvl"


def look_at_level(level: int) -> WhatTheLevelHas:
    if not level_file(level).exists():
        raise NoSuchLevel(f"there is no level {level}")
    content = ElementTree.parse(level_file(level))
    rays = [ray.get("name") for ray in content.iterfind("rayons/r")]
    return WhatTheLevelHas(
        enemies=len(content.findall("badlist/bad")),
        bombs=frozenset({"classic", *(BOMBS_OF_THE_RAYS[ray] for ray in rays if ray in BOMBS_OF_THE_RAYS)}),
    )


def check_plan(file: Path) -> list[str]:
    try:
        plan = read_plan(file.read_text())
        mistakes = find_mistakes(plan, look_at_level(plan.level))
    except (PlanError, NoSuchLevel) as error:
        return [str(error)]
    if file.name != f"{plan.level:03}.toml":
        mistakes.append(f"the plan of level {plan.level} must be in {plan.level:03}.toml")
    return mistakes


def compare(plan: Plan, route: FollowedRoute) -> list[str]:
    """When the route reaches each step of the plan."""
    return [
        f"{step.name}: " + _tell_when(frame, step.before_frame)
        for step, frame in zip(plan.steps, plan.reached_in(route.frames), strict=True)
    ]


def _tell_when(frame: int | None, planned: int) -> str:
    if frame is None:
        return "done otherwise"
    if frame > planned:
        return f"frame {frame}, {frame - planned} frames late"
    return f"frame {frame}, {planned - frame} frames early"


def follow_route(level: int, entrance: str, holds: Sequence[tuple[str, int]]) -> FollowedRoute:
    keys = " ".join(f"{keys or '-'}*{frames}" for keys, frames in holds)
    command = [str(FOLLOW_ROUTE), str(level_file(level))]
    told = subprocess.run(command, input=f"{entrance}\n{keys}\n", capture_output=True, text=True, check=True)
    *frames, outcome = told.stdout.splitlines()
    return FollowedRoute([_read_frame(line) for line in frames], outcome)


def _read_frame(line: str) -> WhatHappens:
    _, x, y, bomb_kind, _, bombs, _, frozen, _, enemies = line.split()
    return WhatHappens(
        column=int(float(x) // CELL),
        row=min(int(float(y) // CELL), LAST_ROW),
        bomb_kind=bomb_kind,
        bombs=int(bombs),
        frozen=int(frozen),
        enemies=int(enemies),
    )


def main(*, follows_routes: bool) -> int:
    mistakes = [f"{file.name}: {mistake}" for file in sorted(PLANS.glob("*.toml")) for mistake in check_plan(file)]
    if follows_routes and not mistakes:
        for part in json.loads(ROUTES.read_text()):
            file = PLANS / f"{part['level']:03}.toml"
            if not file.exists():
                continue
            route = follow_route(part["level"], part["entrance"], part["holds"])
            print(f"level {part['level']}: {route.outcome} at frame {len(route.frames)}")
            print("\n".join(f"  {line}" for line in compare(read_plan(file.read_text()), route)))
            if route.outcome != "left":
                mistakes.append(f"level {part['level']}: the route does not leave the level")
    for mistake in mistakes:
        print(mistake, file=sys.stderr)
    return 1 if mistakes else 0


if __name__ == "__main__":
    sys.exit(main(follows_routes="--follow" in sys.argv[1:]))
