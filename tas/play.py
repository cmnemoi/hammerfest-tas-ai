"""Plays the runs of the project in the real game, from the menu.

A new run goes in RUNS, and in the matrix of .github/workflows/ci-cd.yaml.

Usage: play.py RUN...
"""

import argparse
from collections.abc import Callable, Mapping, Sequence
from dataclasses import dataclass
from pathlib import Path

import cenotaph
import grotte
import run as speedrun
from contree import WATCHED as WATCHED_IN_A_CONTREE
from entrance import Entrance, describe_entrance
from game_files import CENOTAPHE_DE_BYAKUREN, DERNIERS_ORDRES, GROTTE_DES_HEROS, HAMMERFEST_DELUXE, Contree, prepare
from levels import Level, level_file
from order import ORDERS, Order, check_order, describe_entrance_of_the_order, tell_order
from real_game import Picture, RealGame


@dataclass(frozen=True)
class KeptRun:
    route: Path
    contree: Contree
    watched: Mapping[str, str]
    """What tells whether the run reaches its goal."""
    check: Callable[[speedrun.Run, Sequence[Picture]], None]
    """It fails if the run does not reach its goal."""
    describe_entrance: Callable[[Entrance, Sequence[str]], str]
    level_file: Callable[[Level], Path | None]
    frames_until_the_goal: Callable[[speedrun.Run, Sequence[Picture]], int]
    """From the menu, or from the moment the level becomes playable for an order."""
    ends_with_a_crystal: bool = False

    def play(
        self, run: speedrun.Run, *, also_watched: Mapping[str, str] = {}, photographs: Mapping[int, Path] = {}
    ) -> list[Picture]:
        """In the real game, from the picture just before the first frame. It fails like the check."""
        with RealGame(
            prepare(run.options, self.contree),
            watched={**self.watched, **also_watched},
            time_of_the_first_roll=run.time_of_the_first_roll,
            takes_photographs=bool(photographs),
        ) as game:
            pictures = game.play_for_good(speedrun.keys_of(run.levels), photographs).pictures
        self.check(run, pictures)
        return [game.beginning.picture, *pictures]


def _of_order(order: Order) -> KeptRun:
    return KeptRun(
        order.route,
        DERNIERS_ORDRES,
        watched=order.watched,
        check=lambda _, pictures: tell_order(order, pictures),
        describe_entrance=lambda entrance, _: describe_entrance_of_the_order(order, entrance),
        level_file=lambda level: order.level_file if level == order.level else None,
        frames_until_the_goal=lambda _, pictures: check_order(order, pictures).frames_until_the_crystal,
        ends_with_a_crystal=True,
    )


def _through_the_levels(route: Path) -> KeptRun:
    return KeptRun(
        route,
        HAMMERFEST_DELUXE,
        speedrun.WATCHED_IN_A_RUN,
        speedrun.tell_run,
        describe_entrance,
        level_file,
        frames_until_the_goal=lambda run, _: speedrun.frames_until_the_last_exit(run.levels),
    )


def _of_the_cenotaph() -> KeptRun:
    return KeptRun(
        cenotaph.ROUTE,
        CENOTAPHE_DE_BYAKUREN,
        watched=WATCHED_IN_A_CONTREE,
        check=cenotaph.tell_cenotaph,
        describe_entrance=cenotaph.describe_entrance_of_the_room,
        level_file=cenotaph.level_file,
        frames_until_the_goal=lambda run, _: speedrun.frames_until_the_last_exit(run.levels),
    )


def _of_the_grotte() -> KeptRun:
    return KeptRun(
        grotte.ROUTE,
        GROTTE_DES_HEROS,
        watched=WATCHED_IN_A_CONTREE,
        check=grotte.tell_grotte,
        describe_entrance=grotte.describe_entrance_of_the_level,
        level_file=grotte.level_file,
        frames_until_the_goal=lambda run, _: speedrun.frames_until_the_last_exit(run.levels),
    )


RUNS = {
    "speedrun": _through_the_levels(speedrun.ROUTE),
    "speedrun_rng": _through_the_levels(speedrun.ROUTE_WITH_OBJECTS),
    "speedrun_any": _through_the_levels(speedrun.ROUTE_THROUGH_DIFFILAND),
    **{order.route.stem: _of_order(order) for order in ORDERS.values() if order.route.exists()},
    "cenotaphe_de_byakuren": _of_the_cenotaph(),
    "grotte_des_heros": _of_the_grotte(),
}


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("runs", nargs="+", choices=RUNS)
    for name in parser.parse_args().runs:
        RUNS[name].play(speedrun.read_run(RUNS[name].route))


if __name__ == "__main__":
    main()
