"""Looks for a quicker way to do an order, and keeps it in its route.

The fast game searches, then the real game plays what it finds from the menu: only an order that is
done there, sooner than the current one, replaces it. Another seed finds other ways.

Usage: find_order.py NAME ROUNDS SEED
"""

import subprocess
import sys
from collections.abc import Callable, Sequence
from dataclasses import replace
from functools import partial
from pathlib import Path

from chain import Route, read_routes
from order import ORDERS, Order, OrderDone, OrderMissed, play_order
from run import Run, read_run, write_run

ROOT = Path(__file__).resolve().parents[1]
FIND_ORDER = ROOT / "fast-game/target/release/find_order"
ROUTES_PLAYED_IN_THE_REAL_GAME = 4


def keep_the_quickest_order(run: Run, routes: Sequence[Route], play: Callable[[Run], OrderDone]) -> Run:
    quickest, fewest_frames = run, play(run).frames_until_the_crystal
    for route in routes:
        candidate = _with_the_order_done_by(route, run)
        try:
            frames = play(candidate).frames_until_the_crystal
        except OrderMissed as missed:
            print(f"refused by the real game: {missed}")
            continue
        print(f"done in {frames} frames")
        if frames < fewest_frames:
            quickest, fewest_frames = candidate, frames
    return quickest


def _with_the_order_done_by(route: Route, run: Run) -> Run:
    *way, order = run.levels
    return replace(run, levels=(*way, replace(order, holds=tuple(route))))


def find_routes(order: Order, entrance: str, rounds: int, seed: int) -> list[Route]:
    command = [FIND_ORDER, order.name, order.level_file, rounds, ROUTES_PLAYED_IN_THE_REAL_GAME, seed]
    return read_routes(
        subprocess.run([*map(str, command)], input=entrance, stdout=subprocess.PIPE, text=True, check=True).stdout
    )


def main(order: Order, rounds: int, seed: int) -> None:
    current = read_run(order.route)
    routes = find_routes(order, current.levels[-1].entrance, rounds, seed)
    quickest = keep_the_quickest_order(current, routes, partial(play_order, order))
    if quickest == current:
        print("nothing quicker than the current order")
        return
    write_run(quickest, order.route)
    print(f"{order.route.name} is written: python tas/libtas_movie.py writes its movie again")


if __name__ == "__main__":
    name, *numbers = sys.argv[1:]
    main(ORDERS[name], *map(int, numbers))
