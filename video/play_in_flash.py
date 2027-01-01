"""Plays runs in the Flash Player of Adobe, and compares the dice with those of Ruffle after each frame.

Everything that moves in the game rolls the dice, so two games with the same dice until the end are the same game.
Flash Player gets the seed of the run: it would take another one by itself.
It needs the simulator, Xvfb, and the libraries GTK 2 and XTest.

Usage: play_in_flash.py RUN...
"""

import argparse
import json
import os
import subprocess
import sys
import tempfile
from collections.abc import Mapping, Sequence
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from urllib.parse import quote, urlencode

from flash_player import DRIVER, FLASH_PLAYER, get_flash_player
from game_files import Contree, prepare
from game_server import served
from libtas_movie import CODES, ticks_of_the_keys
from play import RUNS, KeptRun
from real_game import Picture
from run import Run, keys_of, read_run
from ticks import Tick, lasts_as_usual
from virtual_screen import virtual_screen

SECONDS_TO_LAUNCH = 60
FEWEST_FRAMES_PER_SECOND = 20
"""Flash Player plays about 115 of them on a computer that does nothing else."""

LONGEST_ERROR = 3000

type Dice = Mapping[int, int]
"""The state of the dice, by the frame that has just been played."""


class FlashStopped(Exception):
    pass


class PlayedOtherwise(Exception):
    pass


def flash_plays_it_like_ruffle(run: Run) -> bool:
    """After a long frame, Ruffle catches up and Flash Player does not. The time also goes back to 0 later in Ruffle."""
    return lasts_as_usual(keys_of(run.levels))


def compare_with_flash(kept: KeptRun) -> list[int]:
    """The frames where Flash Player rolls the dice at another moment, without any effect on the run."""
    run = read_run(kept.route)
    prepare(run.options, kept.contree)  # Now, or the two games would both write the same files.
    with ThreadPoolExecutor() as beside_ruffle:
        flash = beside_ruffle.submit(play_in_flash, run, kept.contree)
        pictures = kept.play(run)
        return check_same_dice(dice_after_each_tick(ticks_of_the_keys(run), pictures), flash.result())


def play_in_flash(run: Run, contree: Contree, photographs: Mapping[int, Path] = {}) -> list[int]:
    """The state of the dice after each tick of the run. A photograph is taken after its frame."""
    get_flash_player()
    files = prepare(run.options, contree)
    ticks = ticks_of_the_keys(run)
    with tempfile.TemporaryDirectory() as home, served(files) as server, virtual_screen() as display:
        orders, dice = Path(home) / "orders", Path(home) / "dice"
        orders.write_text(orders_of(ticks, photographs))
        driven = {
            "LD_PRELOAD": str(DRIVER),
            "FLASH_ORDERS": str(orders),
            "FLASH_DICE": str(dice),
            "FLASH_FIRST_ROLL": str(run.time_of_the_first_roll),
        }
        command = [str(FLASH_PLAYER), address_of_the_game(server, files)]
        seconds = SECONDS_TO_LAUNCH + len(ticks) / FEWEST_FRAMES_PER_SECOND
        play_to_the_end(
            command, {**os.environ, "HOME": home, "DISPLAY": display, **driven}, Path(home) / "log", seconds=seconds
        )
        return [int(state) for state in dice.read_text().split()]


def play_to_the_end(command: Sequence[str], environment: Mapping[str, str], log: Path, *, seconds: float) -> None:
    with log.open("w") as output:
        try:
            subprocess.run(command, env=environment, stdout=output, stderr=output, timeout=seconds, check=True)
        except (subprocess.CalledProcessError, subprocess.TimeoutExpired) as failure:
            last_words = log.read_text(errors="replace")[-LONGEST_ERROR:]
            raise FlashStopped(f"Flash Player did not play the run to its end\n{last_words}") from failure


def address_of_the_game(server: str, files: Path) -> str:
    parameters = json.loads((files / "params.json").read_text())
    return f"{server}/assets/loader.swf?{urlencode(parameters, quote_via=quote)}"


def orders_of(ticks: Sequence[Tick], photographs: Mapping[int, Path] = {}) -> str:
    """What the driver reads: the milliseconds of each frame, the codes of the keys held, then its photograph."""
    orders, frame = [], 0
    for tick in ticks:
        frame += tick.frames_of_the_game
        photograph = [str(photographs[frame])] if frame in photographs else []
        orders.append(" ".join([str(tick.milliseconds), *(CODES[key] for key in tick.keys), *photograph]))
    return "".join(f"{order}\n" for order in orders)


def dice_after_each_tick(ticks: Sequence[Tick], pictures: Sequence[Picture]) -> Dice:
    """In Ruffle, whose first picture is the one before the run. It can play several frames in a tick, Flash never does."""
    dice, frame = {}, 0
    for tick in ticks:
        frame += tick.frames_of_the_game
        dice[frame] = pictures[frame]["dice"]
    return dice


def check_same_dice(expected: Dice, played: Sequence[int]) -> list[int]:
    """The frames where only the moment of a roll differs: the dice are then the same again."""
    if len(played) != len(expected):
        raise FlashStopped(f"Flash Player played {len(played)} frames out of {len(expected)}")
    compared = zip(expected.items(), played, strict=True)
    is_same = {frame: dice == other for (frame, dice), other in compared}
    last_same_frame = max((frame for frame, same in is_same.items() if same), default=0)
    if parted_at := next((frame for frame in is_same if frame > last_same_frame), None):
        raise PlayedOtherwise(f"the dice are not the same from frame {parted_at} on")
    return [frame for frame, same in is_same.items() if not same]


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("runs", nargs="+", choices=RUNS)
    names = parser.parse_args().runs
    with_another_end = []
    for name in names:
        try:
            rolled_at_another_moment = compare_with_flash(RUNS[name])
        except PlayedOtherwise as difference:
            print(f"{name}: Flash Player plays another game, {difference}")
            with_another_end.append(name)
        else:
            print(f"{name}: Flash Player plays the same game as Ruffle{_told(rolled_at_another_moment)}")
    if with_another_end:
        sys.exit(f"not the same in Flash Player: {', '.join(with_another_end)}")


def _told(frames: Sequence[int]) -> str:
    return f", but rolls the dice at another moment at the frames {', '.join(map(str, frames))}" if frames else ""


if __name__ == "__main__":
    main()
