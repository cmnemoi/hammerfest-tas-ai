"""The plan of a level: which steps lead out of it, where Igor stands at each of them, and by when.

A plan is a TOML file, always of the same shape. The skill write-level-plan explains it.
"""

import re
import tomllib
from collections import Counter
from collections.abc import Collection, Mapping, Sequence
from dataclasses import dataclass, fields
from itertools import pairwise
from operator import eq, ge, gt, le, lt, ne
from typing import TypedDict

LAST_COLUMN = 19
FIRST_ROW = -11
"""Igor falls from there when he enters a level."""
LAST_ROW = 27
"""Igor leaves the level there."""
LAST_ROW_ON_THE_SCREEN = 24
MOST_BOMBS = 2
BOMB_KINDS = ("classic", "black", "blue", "green")
COMPARISONS = {"==": eq, "!=": ne, ">=": ge, "<=": le, ">": gt, "<": lt}
COUNT = re.compile(r"(bombs|frozen|enemies) (==|!=|>=|<=|>|<) (\d+)")
KIND = re.compile(rf"(bomb_kind) (==|!=) ({'|'.join(BOMB_KINDS)})")

type Cells = tuple[int, int]
"""The first and the last column, or row, of a zone."""


class PlanError(Exception):
    """The file does not have the shape of a plan."""


class WhatHappens(TypedDict):
    """The game at one frame."""

    column: int
    row: int
    bomb_kind: str
    bombs: int
    frozen: int
    enemies: int


@dataclass(frozen=True)
class WhatTheLevelHas:
    enemies: int
    bombs: Collection[str]


@dataclass(frozen=True)
class Condition:
    measure: str
    comparison: str
    value: int | str

    def is_met(self, seen: WhatHappens) -> bool:
        return COMPARISONS[self.comparison](seen[self.measure], self.value)


@dataclass(frozen=True)
class Step:
    name: str
    when: tuple[Condition, ...]
    columns: Cells
    rows: Cells
    before_frame: int

    def is_reached(self, seen: WhatHappens) -> bool:
        is_there = self.columns[0] <= seen["column"] <= self.columns[1] and self.rows[0] <= seen["row"] <= self.rows[1]
        return is_there and all(condition.is_met(seen) for condition in self.when)


@dataclass(frozen=True)
class Plan:
    level: int
    idea: str
    record_frame: int
    target_frame: int
    steps: tuple[Step, ...]

    def reached_in(self, frames: Sequence[WhatHappens]) -> list[int | None]:
        """At which frame each step is reached, after the ones before it. The first frame is number 1."""
        reached: list[int | None] = []
        last_reached = 0
        for step in self.steps:
            after_the_last_one = enumerate(frames[last_reached:], start=last_reached + 1)
            frame = next((number for number, seen in after_the_last_one if step.is_reached(seen)), None)
            reached.append(frame)
            last_reached = frame or last_reached
        return reached


def read_plan(text: str) -> Plan:
    try:
        content = tomllib.loads(text)
    except tomllib.TOMLDecodeError as error:
        raise PlanError(f"this is not TOML: {error}") from error
    _check_fields(content, Plan, "a plan")
    return Plan(
        level=_whole_number(content, "level"),
        idea=_text(content, "idea"),
        record_frame=_whole_number(content, "record_frame"),
        target_frame=_whole_number(content, "target_frame"),
        steps=tuple(_read_step(step, f"step {number}: ") for number, step in enumerate(content["steps"], start=1)),
    )


def _read_step(content: Mapping[str, object], place: str) -> Step:
    _check_fields(content, Step, "a step", place)
    return Step(
        name=_text(content, "name", place),
        when=tuple(_read_condition(text, place) for text in _text(content, "when", place).split(" and ")),
        columns=_cells(content, "columns", place),
        rows=_cells(content, "rows", place),
        before_frame=_whole_number(content, "before_frame", place),
    )


def _read_condition(text: str, place: str) -> Condition:
    if count := COUNT.fullmatch(text):
        return Condition(count[1], count[2], int(count[3]))
    if kind := KIND.fullmatch(text):
        return Condition(kind[1], kind[2], kind[3])
    raise PlanError(f"{place}cannot read the condition {text!r}")


def _check_fields(content: Mapping[str, object], shape: type, name: str, place: str = "") -> None:
    expected = [field.name for field in fields(shape)]
    for field in expected:
        if field not in content:
            raise PlanError(f"{place}{field} is missing")
    for field in content:
        if field not in expected:
            raise PlanError(f"{place}{field} is not a field of {name}")


def _whole_number(content: Mapping[str, object], field: str, place: str = "") -> int:
    number = content[field]
    if type(number) is not int:
        raise PlanError(f"{place}{field} must be a whole number")
    return number


def _text(content: Mapping[str, object], field: str, place: str = "") -> str:
    text = content[field]
    if not isinstance(text, str):
        raise PlanError(f"{place}{field} must be a text")
    return text


def _cells(content: Mapping[str, object], field: str, place: str) -> Cells:
    match content[field]:
        case [int(first), int(last)]:
            return first, last
    raise PlanError(f"{place}{field} must be two whole numbers")


def find_mistakes(plan: Plan, level: WhatTheLevelHas) -> list[str]:
    """What makes the plan impossible in this level, even before anyone plays it."""
    return [
        *_mistakes_of_the_whole(plan),
        *(f"step {step.name!r}: {mistake}" for step in plan.steps for mistake in _mistakes_of_a_step(step, level)),
        *_mistakes_of_the_way_out(plan),
    ]


def _mistakes_of_the_whole(plan: Plan) -> list[str]:
    mistakes = []
    if not plan.idea.strip():
        mistakes.append("the idea is empty")
    if plan.target_frame >= plan.record_frame:
        mistakes.append("the target is not quicker than the record")
    names = Counter(step.name for step in plan.steps)
    mistakes += [f"two steps are named {name!r}" for name, count in names.items() if count > 1]
    for before, after in pairwise(plan.steps):
        if after.before_frame <= before.before_frame:
            mistakes.append(f"step {after.name!r} is not after the step before it")
    return mistakes


def _mistakes_of_a_step(step: Step, level: WhatTheLevelHas) -> list[str]:
    mistakes = ["before the first frame"] if step.before_frame < 1 else []
    for name, (first, last), limits in (
        ("columns", step.columns, (0, LAST_COLUMN)),
        ("rows", step.rows, (FIRST_ROW, LAST_ROW)),
    ):
        if not limits[0] <= first <= last <= limits[1]:
            mistakes.append(f"{name} {first} to {last} are not in the level")
    most = {"bombs": MOST_BOMBS, "frozen": level.enemies, "enemies": level.enemies}
    for condition in step.when:
        if condition.measure == "bomb_kind":
            if condition.value not in level.bombs:
                mistakes.append(f"no ray of the level gives {condition.value} bombs")
        elif condition.value > most[condition.measure]:
            mistakes.append(f"there are never {condition.value} {condition.measure}")
    return mistakes


def _mistakes_of_the_way_out(plan: Plan) -> list[str]:
    way_out = plan.steps[-1]
    mistakes = []
    if Condition("enemies", "==", 0) not in way_out.when:
        mistakes.append("the last step does not wait for enemies == 0")
    if way_out.rows[1] <= LAST_ROW_ON_THE_SCREEN:
        mistakes.append("the last step does not reach the bottom of the level")
    if way_out.before_frame != plan.target_frame:
        mistakes.append(f"the last step ends at frame {way_out.before_frame}, not at the target")
    return mistakes
