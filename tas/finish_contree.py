"""Finishes the hard levels of a superplay, one after the other.

Several hunts of the fast game look for a way through a level at the same time, each from its own ideas. The real
game plays the quickest ones, and the next level starts where it left them. The route is written after each level,
so the same command goes on from there. The superplays are in superplays.py.

When the real game refuses the quickest route, the fast game got a rule wrong. The level is then written in
build/recordings, and this command tells where the two games part:
cargo test --release --test like_the_real_game random_games -- --ignored

See docs/finish-a-hard-contree.md.

Usage: finish_contree.py SUPERPLAY FIRST_LEVEL LAST_LEVEL ROUTE_FILE
"""

import argparse
import subprocess
from collections.abc import Sequence
from concurrent.futures import ThreadPoolExecutor
from dataclasses import dataclass, replace
from functools import partial
from itertools import count, islice
from pathlib import Path

from chain import (
    Arrival,
    Chain,
    Route,
    RouteRefusedByTheRealGame,
    arrive_after,
    arrive_from_the_menu,
    finish_otherwise_with_the_fast_game,
    frames_of,
    read_routes,
)
from game_files import prepare
from levels import Level, read_level
from real_game import TIME_OF_THE_FIRST_ROLL, Hold, RealGame
from run import Run, keys_of, read_run, write_run
from scene import WATCHED, WATCHED_BETWEEN_LEVELS, describe
from superplay import Superplay
from superplays import SUPERPLAYS

ROOT = Path(__file__).resolve().parents[1]
FINISH_LEVEL = ROOT / "fast-game/target/release/finish_level"
TRACES = ROOT / "build/hunts"
RECORDINGS = ROOT / "build/recordings"
ROUTES_WANTED = 8
PASSES_TO_INSIST = 6
"""A hunt that insists stops at its first way out."""


@dataclass(frozen=True)
class Style:
    """Some levels only give in to a hunt of one style, and nothing tells which one before."""

    passes_for_one_in_crowds: int
    """How many passes take about as long as one pass of a hunt in crowds."""
    explorations_from_a_step: int
    beginnings_kept: int
    longest_step: int
    flags: tuple[str, ...] = ()


IN_CROWDS = Style(1, explorations_from_a_step=96, beginnings_kept=200, longest_step=400, flags=("--crowds",))
THOROUGH = Style(8, explorations_from_a_step=96, beginnings_kept=200, longest_step=400)
SWIFT = Style(48, explorations_from_a_step=16, beginnings_kept=100, longest_step=600)
STYLES = (IN_CROWDS, THOROUGH, IN_CROWDS, SWIFT)
"""In turn, one seed after the other."""
HUNTS_FOR_A_LEAP = 5
"""It takes long to learn to leap to the far ledges, and few levels need it: one hunt out of five does. So the hunts
of each style do it in turn."""
ATTEMPTS_AT_A_LEVEL = 4


class Hunts:
    """Several hunts from the same entrance. Each call brings new seeds, so a level can be tried again."""

    def __init__(
        self,
        superplay: Superplay,
        *,
        passes: int,
        at_once: int,
        first_seed: int = 0,
        traces: Path = TRACES,
        program: Path = FINISH_LEVEL,
    ) -> None:
        self._superplay = superplay
        self._passes = passes
        self._at_once = at_once
        self._seeds = count(first_seed)
        self._traces = traces
        self._program = program

    def __call__(self, level: Level, entrance: str) -> list[Route]:
        seeds = list(islice(self._seeds, self._at_once))
        quick_ways = self._hunt_together(level, entrance, seeds, ["--quickest"], self._passes)
        ways = quick_ways or self._hunt_together(level, entrance, seeds, [], PASSES_TO_INSIST)
        return sorted(ways, key=frames_of)

    def _hunt_together(
        self, level: Level, entrance: str, seeds: Sequence[int], flags: Sequence[str], passes: int
    ) -> list[Route]:
        """One hunt alone leaves half of the cores idle."""
        hunt = partial(self._hunt, level, entrance, flags, passes)
        with ThreadPoolExecutor(self._at_once) as hunters:
            return [route for routes in hunters.map(hunt, seeds) for route in routes]

    def _hunt(self, level: Level, entrance: str, flags: Sequence[str], passes: int, seed: int) -> list[Route]:
        tricks = ["--ambushes"] if level in self._superplay.levels_that_need_an_ambush else []
        if seed % HUNTS_FOR_A_LEAP == 0:
            tricks.append("--leaps")
        style = STYLES[seed % len(STYLES)]
        effort = [
            *(passes * style.passes_for_one_in_crowds, ROUTES_WANTED, seed),
            *(style.explorations_from_a_step, style.beginnings_kept, style.longest_step),
        ]
        self._traces.mkdir(parents=True, exist_ok=True)
        with (self._traces / f"{self._superplay.route.stem}-{level}-{seed}.txt").open("a") as trace:
            command = [self._program, *flags, *style.flags, *tricks, self._superplay.level_file(level), *effort]
            found = subprocess.run(
                [*map(str, command)], input=entrance, stdout=subprocess.PIPE, stderr=trace, text=True, check=True
            )
        routes = list(read_routes(found.stdout))
        quickest = min(map(frames_of, routes), default=None)
        print(f"  level {level}, seed {seed}: {f'{quickest} frames' if quickest else 'no way out'}", flush=True)
        return routes


def played_from_the_menu(run: Run, start: Arrival, end: Arrival) -> Run:
    """A run that starts from the menu also holds the wait for its first level."""
    if start.routes or not end.routes:
        return replace(run, levels=end.routes)
    first, *others = end.routes
    return replace(run, levels=(replace(first, holds=(Hold("", start.frames), *first.holds)), *others))


def record_the_refusal(superplay: Superplay, run: Run, arrival: Arrival, route: Route) -> None:
    """Frame by frame, for the test that compares the fast game with the real one."""
    with RealGame(
        prepare(run.options, superplay.contree), watched=WATCHED, time_of_the_first_roll=run.time_of_the_first_roll
    ) as game:
        before = game.play(game.beginning, keys_of(run.levels) or [Hold("", arrival.frames)])
        pictures = game.play(before.end, route).pictures
    keys = [hold.keys for hold in route for _ in range(hold.frames)]
    lines = describe(pictures, keys=keys, level=arrival.level)
    RECORDINGS.mkdir(parents=True, exist_ok=True)
    recording = RECORDINGS / f"{superplay.route.stem}-{arrival.level}.txt"
    recording.write_text("\n".join([arrival.entrance, *lines]) + "\n")
    print(f"  the real game refuses {frames_of(route)} frames: see {recording.relative_to(ROOT)}", flush=True)


def finish(
    superplay: Superplay,
    first_level: Level,
    last_level: Level,
    route_file: Path,
    hunts: Hunts,
    *,
    arrivals_kept: int,
    other_entrances: int,
) -> None:
    new_run = Run(superplay.options, TIME_OF_THE_FIRST_ROLL, levels=())
    run = read_run(route_file) if route_file.exists() else new_run
    itinerary = superplay.itinerary
    known = [route for route in run.levels if route.level in itinerary.before(first_level)]
    describe_entrance = partial(superplay.describe_entrance, options=run.options)
    with RealGame(
        prepare(run.options, superplay.contree),
        watched=WATCHED_BETWEEN_LEVELS,
        time_of_the_first_roll=run.time_of_the_first_roll,
    ) as game:
        start = (
            arrive_after(game, known, describe_entrance=describe_entrance, itinerary=itinerary)
            if known
            else arrive_from_the_menu(game, level=first_level, describe_entrance=describe_entrance)
        )

        def tell(arrival: Arrival) -> None:
            last = arrival.routes[-1]
            print(f"level {last.level}: {last.frames} frames, {arrival.frames} since the menu", flush=True)
            write_run(played_from_the_menu(run, start, arrival), route_file)

        def record(arrival: Arrival, route: Route) -> None:
            record_the_refusal(superplay, played_from_the_menu(run, start, arrival), arrival, route)

        chain = Chain(
            game,
            hunts,
            describe_entrance=describe_entrance,
            arrivals_kept=arrivals_kept,
            finish_otherwise=finish_otherwise_with_the_fast_game(other_entrances, level_file=superplay.level_file),
            itinerary=itinerary,
            attempts_at_a_level=ATTEMPTS_AT_A_LEVEL,
            on_refusal=record,
        )
        try:
            chain.play_until(itinerary.after(last_level), [start], tell)
        except RouteRefusedByTheRealGame as refusal:
            raise SystemExit(f"{refusal}. The hunts told how far they went in {TRACES.relative_to(ROOT)}.") from None


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("superplay", choices=SUPERPLAYS)
    parser.add_argument("first_level", type=read_level)
    parser.add_argument("last_level", type=read_level)
    parser.add_argument("route_file", type=Path, help="written after each level, and read to go on from it")
    parser.add_argument("--hunts", type=int, default=4, help="how many at the same time, from each arrival")
    parser.add_argument("--passes", type=int, default=1, help="how many times a hunt in crowds goes through the level")
    parser.add_argument("--first-seed", type=int, default=0, help="another one finds other ways")
    parser.add_argument("--arrivals-kept", type=int, default=1)
    parser.add_argument("--other-entrances", type=int, default=1, help="how many other ends of each level to try")
    chosen = parser.parse_args()
    finish(
        SUPERPLAYS[chosen.superplay],
        chosen.first_level,
        chosen.last_level,
        chosen.route_file,
        Hunts(SUPERPLAYS[chosen.superplay], passes=chosen.passes, at_once=chosen.hunts, first_seed=chosen.first_seed),
        arrivals_kept=chosen.arrivals_kept,
        other_entrances=chosen.other_entrances,
    )
