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
        running: dict[int, int] = {}
        while waiting or running:
            while waiting and len(running) < CONTINUATIONS_AT_ONCE:
                index, continuation = waiting.pop(0)
                if continuation.holds:
                    running[self._order_to_play(continuation)] = index
                else:
                    played[index] = Played([], continuation.start)
            if running:
                number, pictures, moment = self._wait_for_a_moment()
                played[running.pop(number)] = Played(pictures, moment)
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

    def _order_to_play(self, continuation: Continuation) -> int:
        """The keys go in one order: copying the game at each change of keys would be slow."""
        holds = ",".join(f"{hold.keys or '-'}*{hold.frames}" for hold in continuation.holds)
        return self._order(continuation.start, f"E {{number}} {holds}")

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
