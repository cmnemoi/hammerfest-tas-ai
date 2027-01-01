"""The keys of a run as a text that people can read and change.

Each line is an action: when it starts, in frames and in seconds, how many frames it lasts, and the keys. What
happens in the game stands behind a #. Only the length and the keys are read back: the rest is there to help.

A run can change how long some frames last: "Jump@499ms".
"""

import re
from collections.abc import Iterator, Mapping, Sequence
from dataclasses import replace
from datetime import UTC, datetime, timedelta

from levels import read_level
from real_game import MILLISECONDS_PER_SECOND, Hold
from run import LevelRoute, Run

WORDS = {
    "L": "Left",
    "R": "Right",
    "U": "Jump",
    "D": "Down",
    "S": "Bomb",
    "X": "Insight",
    "C": "Map",
    "P": "Pause",
    "E": "Enter",
    "K": "K",
    "T": "T",
}
SYMBOLS = {word.lower(): symbol for symbol, word in WORDS.items()}
NO_KEY = "-"
EPOCH = datetime(1970, 1, 1, tzinfo=UTC)
COLUMNS = "# at  second   for  keys"
COLUMN_OF_THE_COMMENTS = 39
MILLISECONDS = re.compile(r"(.+)@(\d+)ms")
LEVEL = re.compile(r"level (\S+), then (\d+) frames without keys")
OPTIONS, FIRST_ROLL = "options:", "first roll:"

type Story = Mapping[int, Sequence[str]]
"""What happens at each frame of a level."""


class UnreadableInputs(Exception):
    pass


def describe_inputs(run: Run, stories: Sequence[Story]) -> str:
    """With one story per level."""
    first_roll = EPOCH + timedelta(microseconds=run.time_of_the_first_roll)
    lines = [f"{OPTIONS} {' '.join(run.options)}".rstrip(), f"{FIRST_ROLL} {first_roll.isoformat()}"]
    for route, story in zip(run.levels, stories, strict=True):
        lines += ["", f"# {route.frames} frames, {route.duration / MILLISECONDS_PER_SECOND:.1f} s"]
        lines += [f"level {route.level}, then {route.wait} frames without keys", COLUMNS]
        lines += _describe_level(route, story)
    return "\n".join(lines) + "\n"


def _describe_level(route: LevelRoute, story: Story) -> Iterator[str]:
    start, milliseconds = 0, 0
    for hold in joined(route.holds):
        action = f"{start:5} {milliseconds / MILLISECONDS_PER_SECOND:7.2f} {hold.frames:5}  {_words_of(hold)}"
        yield _with_comment(action, story.get(start, ()))
        yield from _comments_between(start + 1, start + hold.frames, story)
        start += hold.frames
        milliseconds += hold.duration
    yield from _comments_between(start, start + route.wait, story)


def _comments_between(first_frame: int, end: int, story: Story) -> Iterator[str]:
    for frame in range(first_frame, end):
        if frame in story:
            yield _with_comment("", [f"{frame}: {'; '.join(story[frame])}"])


def _with_comment(action: str, events: Sequence[str]) -> str:
    return f"{action:{COLUMN_OF_THE_COMMENTS}}# {'; '.join(events)}" if events else action


def joined(holds: Sequence[Hold]) -> list[Hold]:
    """Without the empty holds, nor two holds of the same keys and the same time in a row."""
    actions: list[Hold] = []
    for hold in holds:
        keys = "".join(symbol for symbol in WORDS if symbol in hold.keys)
        if actions and (actions[-1].keys, actions[-1].milliseconds) == (keys, hold.milliseconds):
            actions[-1] = replace(actions[-1], frames=actions[-1].frames + hold.frames)
        elif hold.frames:
            actions.append(replace(hold, keys=keys))
    return actions


def _words_of(hold: Hold) -> str:
    words = "+".join(WORDS[symbol] for symbol in hold.keys) or NO_KEY
    return words if hold.milliseconds is None else f"{words}@{hold.milliseconds}ms"


def read_inputs(text: str) -> Run:
    """Without the entrances: only the real game can tell them."""
    options: tuple[str, ...] | None = None
    first_roll: datetime | None = None
    levels: list[LevelRoute] = []
    for number, line in enumerate(text.splitlines(), start=1):
        content = line.partition("#")[0].strip()
        try:
            if content.startswith(OPTIONS):
                options = tuple(content.removeprefix(OPTIONS).split())
            elif content.startswith(FIRST_ROLL):
                first_roll = datetime.fromisoformat(content.removeprefix(FIRST_ROLL).strip())
            elif found := LEVEL.fullmatch(content):
                levels.append(LevelRoute(level=read_level(found[1]), entrance="", holds=(), wait=int(found[2])))
            elif content:
                levels[-1:] = [_continued(levels, _read_hold(content))]
        except ValueError as error:
            raise UnreadableInputs(f"line {number}: {error}") from error
    if options is None or first_roll is None:
        raise UnreadableInputs(f"no line starts with {OPTIONS if options is None else FIRST_ROLL}")
    return Run(options, (first_roll - EPOCH) // timedelta(microseconds=1), tuple(levels))


def _continued(levels: Sequence[LevelRoute], hold: Hold) -> LevelRoute:
    if not levels:
        raise ValueError("these keys come before the first level")
    route = levels[-1]
    return LevelRoute(route.level, route.entrance, (*route.holds, hold), route.wait)


def _read_hold(content: str) -> Hold:
    *_, frames, pressed = ["", *content.split()]
    if not frames.isdecimal():
        raise ValueError(f"{content!r} does not end with a number of frames, then keys")
    if int(frames) == 0:
        raise ValueError("an action of 0 frames")
    if timed := MILLISECONDS.fullmatch(pressed):
        return Hold(_symbols_of(timed[1]), int(frames), int(timed[2]))
    return Hold(_symbols_of(pressed), int(frames))


def _symbols_of(keys: str) -> str:
    words = [] if keys == NO_KEY else keys.split("+")
    if unknown := [word for word in words if word.lower() not in SYMBOLS]:
        raise ValueError(f"unknown key {unknown[0]}: use {', '.join(WORDS.values())}, or {NO_KEY} for no key")
    held = {SYMBOLS[word.lower()] for word in words}
    return "".join(symbol for symbol in WORDS if symbol in held)
