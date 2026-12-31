"""Looks for a quicker way to do the order 15.11.1, and keeps it in tas/order_15.11.1.json.

The fast game searches, then the real game plays what it finds from the menu: only an order that is
done there, sooner than the current one, replaces it. Another seed finds other ways.

Usage: find_order.py ROUNDS SEED
"""

import subprocess
import sys
from collections.abc import Callable, Sequence
from dataclasses import replace
from pathlib import Path

from chain import Route, read_routes
from order import NAME, ROUTE, OrderDone, OrderMissed, play_order
from run import Run, read_run, write_run

ROOT = Path(__file__).resolve().parents[1]
FIND_ORDER = ROOT / "fast-game/target/release/find_order"
LEVEL_FILE = ROOT / f"hammerfest-tas/games/derniers-ordres/src/levels/deepnight/{NAME}/01.lvl"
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


def find_routes(entrance: str, rounds: int, seed: int) -> list[Route]:
    command = [str(FIND_ORDER), str(LEVEL_FILE), str(rounds), str(ROUTES_PLAYED_IN_THE_REAL_GAME), str(seed)]
    return read_routes(subprocess.run(command, input=entrance, stdout=subprocess.PIPE, text=True, check=True).stdout)


def main(rounds: int, seed: int) -> None:
    current = read_run(ROUTE)
    quickest = keep_the_quickest_order(current, find_routes(current.levels[-1].entrance, rounds, seed), play_order)
    if quickest == current:
        print("nothing quicker than the current order")
        return
    write_run(quickest, ROUTE)
    print(f"{ROUTE.name} is written: python tas/libtas_movie.py writes its movie again")


if __name__ == "__main__":
    main(*map(int, sys.argv[1:3]))
