"""Chains the levels: each one starts exactly as the real game left the previous one.

The fast game finds the routes of a level, and the real game plays them. A route counts only if it
leaves the real level at the very frame that was announced. The place, the speed and the dice with
which it arrives in the next level are then the start of the next search.

Usage: chain.py FIRST_LEVEL LAST_LEVEL ROUNDS ARRIVALS_KEPT ROUTE_FILE
"""

import json
import subprocess
import sys
from collections.abc import Callable, Sequence
from dataclasses import dataclass
from pathlib import Path
from typing import Protocol

from entrance import NeverEntered, describe_entrance, find_entrance
from real_game import Continuation, Hold, Moment, Picture, Played, RealGame
from scene import WATCHED

ROOT = Path(__file__).resolve().parents[1]
FIND_ROUTES = ROOT / "fast-game/target/release/find_routes"
LEVELS = ROOT / "hammerfest-tas/games/hammerfest-deluxe/src/levels/adventure"
ROUTES_PLAYED_IN_THE_REAL_GAME = 12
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
    routes: tuple[tuple[int, Route], ...]


class Chain:
    def __init__(self, game: PlaysMoments, find_routes: RouteFinder, *, arrivals_kept: int) -> None:
        self._game = game
        self._find_routes = find_routes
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
        """Plays routes in the real game, up to the next level."""
        tried = [list(route) for route in routes[:ROUTES_PLAYED_IN_THE_REAL_GAME]]
        and_the_transition = [Continuation(arrival.moment, [*route, Hold("", LONGEST_TRANSITION)]) for route in tried]
        entrances = []
        for route, played in zip(tried, self._game.play_all(and_the_transition), strict=True):
            self._game.forget(played.end)
            if leaves_on_its_last_frame(route, played.pictures, arrival.level):
                try:
                    entrances.append((route, find_entrance(played.pictures, level=arrival.level + 1)))
                except NeverEntered:
                    continue
        starts = [
            Continuation(arrival.moment, [*route, Hold("", entrance.frames_before_the_level - frames_of(route))])
            for route, entrance in entrances
        ]
        return [
            Arrival(
                level=arrival.level + 1,
                entrance=describe_entrance(entrance),
                moment=played.end,
                frames=arrival.frames + entrance.frames_before_the_level,
                routes=(*arrival.routes, (arrival.level, route)),
            )
            for (route, entrance), played in zip(entrances, self._game.play_all(starts), strict=True)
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


def save(arrival: Arrival, file: Path) -> None:
    parts = [{"level": level, "holds": [[hold.keys, hold.frames] for hold in route]} for level, route in arrival.routes]
    file.write_text("[\n" + ",\n".join(f"  {json.dumps(part)}" for part in parts) + "\n]\n")


def arrive_in_level_10(game: RealGame, route: Route) -> Arrival:
    """The route of level 0 ends on the first frame of level 10."""
    pictures = game.play(game.beginning, route).pictures
    entrance = find_entrance(pictures, level=10)
    end = Hold(route[-1].keys, route[-1].frames - (len(pictures) - entrance.frames_before_the_level))
    moment = game.play(game.beginning, [*route[:-1], end]).end
    return Arrival(10, describe_entrance(entrance), moment, entrance.frames_before_the_level, ((0, route),))


def main(first_level: int, last_level: int, rounds: int, arrivals_kept: int, route_file: Path) -> None:
    known = {part["level"]: [Hold(*hold) for hold in part["holds"]] for part in json.loads(route_file.read_text())}

    def play_the_known_routes_first(level: int, entrance: str) -> Sequence[Route]:
        return [known[level]] if level < first_level else find_routes_with_the_fast_game(rounds)(level, entrance)

    def tell(arrival: Arrival) -> None:
        level, route = arrival.routes[-1]
        print(f"level {level}: {frames_of(route)} frames, {arrival.frames} since the start", flush=True)
        save(arrival, route_file)

    with RealGame(watched=WATCHED) as game:
        chain = Chain(game, play_the_known_routes_first, arrivals_kept=arrivals_kept)
        chain.play_until(last_level + 1, [arrive_in_level_10(game, known[0])], tell)


if __name__ == "__main__":
    first, last, rounds, kept = map(int, sys.argv[1:5])
    main(first, last, rounds, kept, Path(sys.argv[5]))
