"""Plays the real game in the simulator, and comes back to any moment of it.

A moment is a frozen process of the simulator. Playing on from a moment copies it, so one moment
can be continued in many ways.
"""

import re
import socket
import subprocess
import tempfile
from collections.abc import Mapping, Sequence
from dataclasses import dataclass, field
from pathlib import Path
from typing import Self, TextIO

BUILD = Path(__file__).resolve().parents[1] / "build"
SIMULATOR = [str(BUILD / "tasprobe")]

TIME_OF_THE_FIRST_ROLL = 1791142419001000
"""In microseconds since 1970. The clock of the simulator stands still, so that the seed of the dice is this time."""

FRAMES_BEFORE_THE_MENU = 100
FRAMES_AFTER_THE_CLICK = 1
CONTINUATIONS_AT_ONCE = 12

type Value = float | bool | str | None
type Picture = dict[str, Value]
"""What is watched in the game, at one frame."""


@dataclass(frozen=True)
class Hold:
    """Holds keys, among L, R, U, D and S for the space bar, for some frames."""

    keys: str
    frames: int


@dataclass(frozen=True, eq=False)
class Moment:
    picture: Picture
    orders: TextIO = field(repr=False)


@dataclass(frozen=True)
class Continuation:
    start: Moment
    holds: Sequence[Hold]


@dataclass(frozen=True)
class Played:
    pictures: list[Picture]
    end: Moment


@dataclass
class _Ongoing:
    continuation: Continuation
    reached: Moment
    pictures: list[Picture] = field(default_factory=list)
    holds_played: int = 0

    @property
    def is_finished(self) -> bool:
        return self.holds_played == len(self.continuation.holds)


class RealGame:
    def __init__(
        self,
        game_files: Path,
        *,
        watched: Mapping[str, str],
        simulator: Sequence[str] = SIMULATOR,
        time_of_the_first_roll: int = TIME_OF_THE_FIRST_ROLL,
    ) -> None:
        """Starts a game. `game_files` comes from prepare(), with the options of the run. `watched` maps the names given in the pictures to paths in the game."""
        self._names = ["frame", "dice", *watched]
        self._folder = tempfile.TemporaryDirectory()
        address = f"{self._folder.name}/moments"
        self._arrivals = socket.socket(socket.AF_UNIX)
        self._arrivals.bind(address)
        self._arrivals.listen(4 * CONTINUATIONS_AT_ONCE)
        self._last_number = 0
        without_pictures = "0"
        command = [*simulator, str(game_files), str(time_of_the_first_roll), without_pictures, "tree", address]
        command += [str(FRAMES_BEFORE_THE_MENU), str(FRAMES_AFTER_THE_CLICK), *watched.values()]
        self._process = subprocess.Popen(command, stderr=subprocess.DEVNULL)
        _, _, self.beginning = self._wait_for_a_moment()

    def __enter__(self) -> Self:
        return self

    def __exit__(self, *_: object) -> None:
        self.forget(self.beginning)
        self._arrivals.close()
        self._process.wait()
        self._folder.cleanup()

    def play(self, start: Moment, holds: Sequence[Hold]) -> Played:
        return self.play_all([Continuation(start, holds)])[0]

    def play_all(self, continuations: Sequence[Continuation]) -> list[Played]:
        """Plays several continuations in parallel, and gives them back in the same order."""
        played: dict[int, Played] = {}
        waiting = list(enumerate(continuations))
        running: dict[int, tuple[int, _Ongoing]] = {}
        while waiting or running:
            while waiting and len(running) < CONTINUATIONS_AT_ONCE:
                index, continuation = waiting.pop(0)
                ongoing = _Ongoing(continuation, continuation.start)
                if ongoing.is_finished:
                    played[index] = Played([], continuation.start)
                else:
                    running[self._play_next_hold(ongoing)] = (index, ongoing)
            if not running:
                continue
            number, pictures, moment = self._wait_for_a_moment()
            index, ongoing = running.pop(number)
            self._advance(ongoing, pictures, moment)
            if ongoing.is_finished:
                played[index] = Played(ongoing.pictures, ongoing.reached)
            else:
                running[self._play_next_hold(ongoing)] = (index, ongoing)
        return [played[index] for index in range(len(continuations))]

    def call(self, start: Moment, method: str, *numbers: float) -> Moment:
        """Calls a method of the game, to put it in a situation that would be long to reach."""
        self._order(start, f"C {{number}} {method} {','.join(map(str, numbers))}")
        _, _, moment = self._wait_for_a_moment()
        return moment

    def forget(self, moment: Moment) -> None:
        """Frees the memory of a moment that nobody will continue."""
        if not moment.orders.closed:
            moment.orders.write("Q\n")
            moment.orders.close()

    def _advance(self, ongoing: _Ongoing, pictures: list[Picture], moment: Moment) -> None:
        if ongoing.reached is not ongoing.continuation.start:
            self.forget(ongoing.reached)
        ongoing.reached = moment
        ongoing.pictures += pictures
        ongoing.holds_played += 1

    def _play_next_hold(self, ongoing: _Ongoing) -> int:
        hold = ongoing.continuation.holds[ongoing.holds_played]
        return self._order(ongoing.reached, f"E {{number}} {hold.keys or '-'} {hold.frames}")

    def _order(self, moment: Moment, order: str) -> int:
        self._last_number += 1
        moment.orders.write(order.format(number=self._last_number) + "\n")
        moment.orders.flush()
        return self._last_number

    def _wait_for_a_moment(self) -> tuple[int, list[Picture], Moment]:
        connection, _ = self._arrivals.accept()
        orders = connection.makefile("rw")
        connection.close()
        number, _, rows = orders.readline().rstrip("\n").partition("|")
        pictures = [self._read_picture(row) for row in rows.split(";")]
        return int(number), pictures, Moment(pictures[-1], orders)

    def _read_picture(self, row: str) -> Picture:
        return dict(zip(self._names, map(_read_value, row.split(",")), strict=True))


def _read_value(text: str) -> Value:
    match text:
        case "true" | "false":
            return text == "true"
        case "undefined" | "ERR" | "null":
            return None
    if dice := re.search(r"u_value: (\d+)", text):
        return int(dice[1])
    try:
        return float(text)
    except ValueError:
        return text
