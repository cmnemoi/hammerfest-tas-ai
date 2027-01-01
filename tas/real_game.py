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

MILLISECONDS_PER_FRAME = 25
MILLISECONDS_PER_SECOND = 1000
FRAMES_BEFORE_THE_MENU = 100
FRAMES_AFTER_THE_CLICK = 1
CONTINUATIONS_AT_ONCE = 12

type Value = float | bool | str | None
type Picture = dict[str, Value]
"""What is watched in the game, at one frame."""


@dataclass(frozen=True)
class Hold:
    """Holds keys, for some frames: L, R, U, D, S for the space bar, C for the map, P for the pause, E for Enter, X, K, and T."""

    keys: str
    frames: int
    milliseconds: int | None = None
    """How much the clock of the game advances at each frame. Nothing: 25, as usual. 0: Ruffle catches up."""

    @property
    def duration(self) -> int:
        """In milliseconds."""
        return self.frames * (MILLISECONDS_PER_FRAME if self.milliseconds is None else self.milliseconds)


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
        takes_photographs: bool = False,
    ) -> None:
        """Starts a game. `game_files` comes from prepare(), with the options of the run. `watched` maps the names given in the pictures to paths in the game.

        A game that takes photographs needs a Vulkan driver, and can only play for good: the driver does not survive
        the copy of its process.
        """
        self._names = ["frame", "dice", *watched]
        self._folder = tempfile.TemporaryDirectory()
        address = f"{self._folder.name}/moments"
        self._arrivals = socket.socket(socket.AF_UNIX)
        self._arrivals.bind(address)
        self._arrivals.listen(4 * CONTINUATIONS_AT_ONCE)
        self._last_number = 0
        draws = "1" if takes_photographs else "0"
        command = [*simulator, str(game_files), str(time_of_the_first_roll), draws, "tree", address]
        command += [str(FRAMES_BEFORE_THE_MENU), str(FRAMES_AFTER_THE_CLICK), *watched.values()]
        self._process = subprocess.Popen(command, stderr=subprocess.DEVNULL)
        _, _, self.beginning = self._wait_for_a_moment()
        self._moment_of_the_first_process = self.beginning

    def __enter__(self) -> Self:
        return self

    def __exit__(self, *_: object) -> None:
        self.forget(self._moment_of_the_first_process)
        self._arrivals.close()
        self._process.wait()
        self._folder.cleanup()

    def play(self, start: Moment, holds: Sequence[Hold]) -> Played:
        return self.play_all([Continuation(start, holds)])[0]

    def play_for_good(self, holds: Sequence[Hold], photographs: Mapping[int, Path] | None = None) -> Played:
        """Plays from the beginning, which nobody can continue any more. A photograph is taken after its frame."""
        taken = "\t".join(f"{frame}={photograph}" for frame, photograph in (photographs or {}).items())
        self._order(self.beginning, f"P {{number}} {_in_one_order(holds)} {taken}")
        self.beginning.orders.close()
        _, pictures, self._moment_of_the_first_process = self._wait_for_a_moment()
        return Played(pictures, self._moment_of_the_first_process)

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
        return self._order(continuation.start, f"E {{number}} {_in_one_order(continuation.holds)}")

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


def _in_one_order(holds: Sequence[Hold]) -> str:
    """Copying the game at each change of keys would be slow."""
    return ",".join(f"{_pressed_in(hold)}*{hold.frames}" for hold in holds)


def _pressed_in(hold: Hold) -> str:
    keys = hold.keys or "-"
    return keys if hold.milliseconds is None else f"{keys}@{hold.milliseconds}"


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
