"""Plays the runs of the project in the real game, from the menu.

A new run goes in RUNS, and in the matrix of .github/workflows/ci-cd.yaml.

Usage: play.py RUN...
"""

import argparse
from collections.abc import Callable, Sequence
from dataclasses import dataclass
from functools import partial
from pathlib import Path

import run as speedrun
from entrance import Entrance, describe_entrance
from game_files import DERNIERS_ORDRES, HAMMERFEST_DELUXE, Contree
from levels import Level, level_file
from order import ORDERS, Order, describe_entrance_of_the_order, tell_order


@dataclass(frozen=True)
class KeptRun:
    route: Path
    contree: Contree
    play: Callable[[speedrun.Run], None]
    """It fails if the run does not reach its goal."""
    describe_entrance: Callable[[Entrance, Sequence[str]], str]
    level_file: Callable[[Level], Path | None]


def _of_order(order: Order) -> KeptRun:
    return KeptRun(
        order.route,
        DERNIERS_ORDRES,
        play=partial(tell_order, order),
        describe_entrance=lambda entrance, _: describe_entrance_of_the_order(order, entrance),
        level_file=lambda level: order.level_file if level == order.level else None,
    )


RUNS = {
    "speedrun": KeptRun(speedrun.ROUTE, HAMMERFEST_DELUXE, speedrun.play_run, describe_entrance, level_file),
    **{order.route.stem: _of_order(order) for order in ORDERS.values() if order.route.exists()},
}


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("runs", nargs="+", choices=RUNS)
    for name in parser.parse_args().runs:
        RUNS[name].play(speedrun.read_run(RUNS[name].route))


if __name__ == "__main__":
    main()
