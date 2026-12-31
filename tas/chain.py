"""Chains the levels: each one starts exactly as the real game left the previous one.

The fast game finds the routes of a level, and the real game plays them. A route counts only if it
leaves the real level at the very frame that was announced. The place, the speed and the dice with
which it arrives in the next level are then the start of the next search.

Usage: chain.py FIRST_LEVEL LAST_LEVEL ROUNDS ARRIVALS_KEPT ROUTE_FILE
"""

import subprocess
import sys
from collections.abc import Callable, Sequence
from dataclasses import dataclass
from itertools import batched
from pathlib import Path
from typing import Protocol

from entrance import NeverEntered, describe_entrance, find_entrance
from game_files import prepare
from real_game import Continuation, Hold, Moment, Picture, Played, RealGame
from run import LevelRoute, Run, first_frames, keys_of, read_run, write_run
from scene import WATCHED_BETWEEN_LEVELS

ROOT = Path(__file__).resolve().parents[1]
FIND_ROUTES = ROOT / "fast-game/target/release/find_routes"
LEVELS = ROOT / "hammerfest-tas/games/hammerfest-deluxe/src/levels/adventure"
MOST_ROUTES_PLAYED_IN_THE_REAL_GAME = 12
LONGEST_TRANSITION = 120

type Route = Sequence[Hold]
type RouteFinder = Callable[[int, str], Sequence[Route]]


class PlaysMoments(Protocol):
    def play_all(self, continuations: Sequence[Continuation]) -> list[Played]: ...
    def forget(self, moment: Moment) -> None: ...


class RouteRefusedByTheRealGame(Exception):
    pass


@dataclass(frozen=True)
class Arrival:
    """The real game just before the first frame of a level, and how it got there."""

    level: int
    entrance: str
    moment: Moment
    frames: int
    routes: tuple[LevelRoute, ...]


class Chain:
    def __init__(
        self, game: PlaysMoments, find_routes: RouteFinder, *, options: Sequence[str], arrivals_kept: int
    ) -> None:
        self._game = game
        self._find_routes = find_routes
        self._options = options
        self._arrivals_kept = arrivals_kept

    def play_until(
        self, level: int, arrivals: Sequence[Arrival], on_progress: Callable[[Arrival], None] = lambda arrival: None
    ) -> list[Arrival]:
        """The quickest ways to arrive in a level, from the quickest one."""
        arrivals = list(arrivals)
        while arrivals[0].level < level:
            arrivals = self._play_one_level(arrivals)
            on_progress(arrivals[0])
        return arrivals

    def _play_one_level(self, arrivals: Sequence[Arrival]) -> list[Arrival]:
        reached = [
            next_arrival
            for arrival in arrivals
            for next_arrival in self._confirm(arrival, self._find_routes(arrival.level, arrival.entrance))
        ]
        if not reached:
            raise RouteRefusedByTheRealGame(f"no route of level {arrivals[0].level} works in the real game")
        reached.sort(key=lambda arrival: arrival.frames)
        for dropped in [*arrivals, *reached[self._arrivals_kept :]]:
            self._game.forget(dropped.moment)
        return reached[: self._arrivals_kept]

    def _confirm(self, arrival: Arrival, routes: Sequence[Route]) -> list[Arrival]:
        """The first routes that work in the real game. The next ones are slower, so they are not played."""
        confirmed: list[Arrival] = []
        for next_ones in batched(routes[:MOST_ROUTES_PLAYED_IN_THE_REAL_GAME], self._arrivals_kept):
            confirmed += self._play_up_to_the_next_level(arrival, next_ones)
            if len(confirmed) >= self._arrivals_kept:
                break
        return confirmed

    def _play_up_to_the_next_level(self, arrival: Arrival, routes: Sequence[Route]) -> list[Arrival]:
        exits = []
        attempts = [Continuation(arrival.moment, route) for route in routes]
        for route, played in zip(routes, self._game.play_all(attempts), strict=True):
            if leaves_on_its_last_frame(route, played.pictures, arrival.level):
                exits.append((route, played))
            else:
                self._game.forget(played.end)

        probes = [Continuation(exit_play.end, [Hold("", LONGEST_TRANSITION)]) for _, exit_play in exits]
        entrances = []
        for (route, exit_play), probe in zip(exits, self._game.play_all(probes), strict=True):
            self._game.forget(probe.end)
            try:
                entrance = find_entrance(exit_play.pictures + probe.pictures, level=arrival.level + 1)
            except NeverEntered:
                self._game.forget(exit_play.end)
                continue
            entrances.append((route, entrance, exit_play.end))

        starts = [
            Continuation(moment, [Hold("", entrance.frames_before_the_level - frames_of(route))])
            for route, entrance, moment in entrances
        ]
        reached = self._game.play_all(starts)
        for _, _, moment in entrances:
            self._game.forget(moment)
        return [
            Arrival(
                level=arrival.level + 1,
                entrance=describe_entrance(entrance, self._options),
                moment=played.end,
                frames=arrival.frames + entrance.frames_before_the_level,
                routes=(
                    *arrival.routes,
                    LevelRoute(
                        level=arrival.level,
                        entrance=arrival.entrance,
                        holds=tuple(route),
                        wait=entrance.frames_before_the_level - frames_of(route),
                    ),
                ),
            )
            for (route, entrance, _), played in zip(entrances, reached, strict=True)
        ]


def frames_of(route: Route) -> int:
    return sum(hold.frames for hold in route)


def leaves_on_its_last_frame(route: Route, pictures: Sequence[Picture], level: int) -> bool:
    frames = frames_of(route)
    return pictures[frames - 2]["level"] == level and pictures[frames - 1]["level"] == level + 1


def read_routes(text: str) -> list[list[Hold]]:
    """Each line is: place of the entrance, number of frames, then holds such as LU*3."""
    return [[_read_hold(word) for word in line.split()[2:]] for line in text.splitlines()]


def _read_hold(word: str) -> Hold:
    keys, frames = word.split("*")
    return Hold(keys.replace("-", ""), int(frames))


def find_routes_with_the_fast_game(rounds: int) -> RouteFinder:
    def find_routes(level: int, entrance: str) -> list[Route]:
        command = [str(FIND_ROUTES), str(LEVELS / f"level{level:03}.lvl"), str(rounds), "24"]
        found = subprocess.run(command, input=entrance, capture_output=True, text=True, check=True)
        return list(read_routes(found.stdout))

    return find_routes


def arrive_in_level_10(game: RealGame, route: Route, options: Sequence[str]) -> Arrival:
    """The route of level 0 goes on without keys until level 10."""
    pictures = game.play(game.beginning, [*route, Hold("", LONGEST_TRANSITION)]).pictures
    entrance = find_entrance(pictures, level=10)
    exit_frame = next(frame for frame, picture in enumerate(pictures, start=1) if picture["level"] == 10)
    level_0 = LevelRoute(
        level=0,
        entrance="",
        holds=tuple(first_frames(route, exit_frame)),
        wait=entrance.frames_before_the_level - exit_frame,
    )
    moment = game.play(game.beginning, keys_of([level_0])).end
    return Arrival(10, describe_entrance(entrance, options), moment, entrance.frames_before_the_level, (level_0,))


def main(first_level: int, last_level: int, rounds: int, arrivals_kept: int, route_file: Path) -> None:
    run = read_run(route_file)
    known = {route.level: route for route in run.levels}

    def play_the_known_routes_first(level: int, entrance: str) -> Sequence[Route]:
        return [known[level].holds] if level < first_level else find_routes_with_the_fast_game(rounds)(level, entrance)

    def tell(arrival: Arrival) -> None:
        last = arrival.routes[-1]
        print(f"level {last.level}: {last.frames} frames, {arrival.frames} since the start", flush=True)
        write_run(Run(run.options, run.time_of_the_first_roll, arrival.routes), route_file)

    with RealGame(
        prepare(run.options), watched=WATCHED_BETWEEN_LEVELS, time_of_the_first_roll=run.time_of_the_first_roll
    ) as game:
        chain = Chain(game, play_the_known_routes_first, options=run.options, arrivals_kept=arrivals_kept)
        chain.play_until(last_level + 1, [arrive_in_level_10(game, known[0].holds, run.options)], tell)


if __name__ == "__main__":
    first, last, rounds, kept = map(int, sys.argv[1:5])
    main(first, last, rounds, kept, Path(sys.argv[5]))
