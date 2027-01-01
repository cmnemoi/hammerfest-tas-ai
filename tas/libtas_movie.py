"""Writes the runs of the project as libTAS movies.

The clock of libTAS runs while Ruffle loads the game, and the dice take their seed from the clock at
the first roll. So the clock has to start earlier than the seed, by the time that loading takes.

When a run changes how long its frames last, each frame of the movie says it.

Usage: libtas_movie.py
"""

import gzip
import io
import tarfile
from datetime import UTC, datetime, timedelta
from pathlib import Path

from play import RUNS
from real_game import MILLISECONDS_PER_FRAME
from run import Run, keys_of, read_run
from ticks import Tick, lasts_as_usual, ticks_of

ROUTES = tuple(kept.route for kept in RUNS.values())
FRAMES_PER_SECOND = 40
MICROSECONDS_OF_LOADING = 100_000
"""Measured with Ruffle 0.8.0 and libTAS 1.4.8: the first roll comes at the 4th frame."""
FRAMES_BEFORE_THE_CLICK = 600
"""The game downloads its files on other threads: they must have ended by then."""
FRAMES_BEFORE_THE_KEYS = FRAMES_BEFORE_THE_CLICK + 2
CODES = {
    "L": "ff51",
    "U": "ff52",
    "R": "ff53",
    "D": "ff54",
    "S": "20",
    "X": "78",
    "C": "63",
    "P": "70",
    "E": "ff0d",
    "K": "6b",
    "T": "74",
}
MOUSE_ON_PLAY = "|M210:260:A:.....:0|"
CLICK_ON_PLAY = "|M210:260:A:1....:0|"
CALLS_TO_THE_CLOCK_BEFORE_IT_ADVANCES = 2000
"""Without this limit Ruffle can freeze: it waits for the clock to advance, but libTAS only advances it when a frame
is drawn. The box of libTAS writes 100, which is too few: on a busy computer Ruffle asks for the time more often than
that while it waits, so the clock advances by 1 ms at random frames, and the same movie plays differently."""


def movie_of(route: Path) -> Path:
    return route.with_suffix(".ltm")


def clock_at_the_launch(run: Run) -> int:
    """In microseconds since 1970."""
    return run.time_of_the_first_roll - MICROSECONDS_OF_LOADING


def frames_of(run: Run) -> list[str]:
    """What is held at each frame, as libTAS writes it."""
    menu = [MOUSE_ON_PLAY] * FRAMES_BEFORE_THE_KEYS
    menu[FRAMES_BEFORE_THE_CLICK] = CLICK_ON_PLAY
    keys = ticks_of_the_keys(run)
    if lasts_as_usual(keys_of(run.levels)):
        return menu + [_frame(tick.keys) for tick in keys]
    return [_lasting(frame, MILLISECONDS_PER_FRAME) for frame in menu] + [
        _lasting(_frame(tick.keys), tick.milliseconds) for tick in keys
    ]


def ticks_of_the_keys(run: Run) -> list[Tick]:
    """The frames of the movie after the menu."""
    return ticks_of(keys_of(run.levels))


def write_movie(run: Run, movie: Path) -> None:
    frames = frames_of(run)
    contents = {
        "config.ini": _settings(len(frames), run),
        "inputs": "".join(f"{frame}\n" for frame in frames),
        "annotations.txt": "",
        "editor.ini": "",
    }
    archived = io.BytesIO()
    with tarfile.open(fileobj=archived, mode="w") as archive:
        for name, text in contents.items():
            entry = tarfile.TarInfo(name)
            entry.size = len(text.encode())
            archive.addfile(entry, io.BytesIO(text.encode()))
    movie.write_bytes(gzip.compress(archived.getvalue(), mtime=0))


def _frame(keys: str) -> str:
    codes = ":".join(CODES[key] for key in keys)
    return f"|K{codes}{MOUSE_ON_PLAY}" if codes else MOUSE_ON_PLAY


def _lasting(frame: str, milliseconds: int) -> str:
    return f"{frame}T1000:{milliseconds}|"


def _settings(frame_count: int, run: Run) -> str:
    seconds, microseconds = divmod(clock_at_the_launch(run), 1_000_000)
    general = {
        "game_name": "ruffle",
        "frame_count": frame_count,
        "mouse_support": "true",
        "nb_controllers": 0,
        "initial_time_sec": seconds,
        "initial_time_nsec": microseconds * 1000,
        "framerate_num": FRAMES_PER_SECOND,
        "framerate_den": 1,
        "rerecord_count": 0,
        "auto_restart": "false",
        "variable_framerate": "false" if lasts_as_usual(keys_of(run.levels)) else "true",
    }
    time_tracking = {"clock_gettime_monotonic": CALLS_TO_THE_CLOCK_BEFORE_IT_ADVANCES}
    return _section("General", general) + _section("mainthread_timetrack", time_tracking)


def _section(name: str, settings: dict[str, str | int]) -> str:
    return "\n".join([f"[{name}]", *(f"{key}={value}" for key, value in settings.items()), "", ""])


def main() -> None:
    for route in ROUTES:
        run, movie = read_run(route), movie_of(route)
        write_movie(run, movie)
        clock = datetime(1970, 1, 1, tzinfo=UTC) + timedelta(microseconds=clock_at_the_launch(run))
        launch = clock.isoformat(timespec="microseconds")
        print(f"{movie.name}: {len(frames_of(run))} frames, clock at the launch {launch}")


if __name__ == "__main__":
    main()
