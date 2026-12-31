"""Plays the runs of the project in the real game, from the menu.

A new run goes in RUNS, and in the matrix of .github/workflows/ci-cd.yaml.

Usage: play.py RUN...
"""

import argparse
from collections.abc import Callable
from dataclasses import dataclass
from pathlib import Path

import order
import run as speedrun
from game_files import DERNIERS_ORDRES, HAMMERFEST_DELUXE, Contree


@dataclass(frozen=True)
class KeptRun:
    route: Path
    contree: Contree
    play: Callable[[], None]


RUNS = {
    "speedrun": KeptRun(speedrun.ROUTE, HAMMERFEST_DELUXE, speedrun.main),
    order.ROUTE.stem: KeptRun(order.ROUTE, DERNIERS_ORDRES, order.main),
}


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("runs", nargs="+", choices=RUNS)
    for name in parser.parse_args().runs:
        RUNS[name].play()


if __name__ == "__main__":
    main()
