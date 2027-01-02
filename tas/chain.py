"""Chains the levels: each one starts exactly as the real game left the previous one.

The fast game finds the routes of a level, and the real game plays them. A route counts only if it
leaves the real level at the very frame that was announced. The place, the speed and the dice with
which it arrives in the next level are then the start of the next search.
"""

import argparse
import math
import subprocess
from collections.abc import Callable, Collection, Sequence
from dataclasses import dataclass, replace
from functools import partial
from itertools import batched
from pathlib import Path
from typing import Protocol

from entrance import STARTS_THE_GAME, Entrance, NeverEntered, describe_entrance, find_entrance
from game_files import prepare
from levels import (
    END_OF_THE_RUN,
    LAST_LEVEL,
    WITHOUT_OBJECTS,
    Itinerary,
    Level,
    itinerary_of,
    level_file,
    level_of,
    read_level,
)
from real_game import Continuation, Hold, Moment, Picture, Played, RealGame
from run import LevelRoute, Run, keys_of, read_run, write_run
from scene import WATCHED_BETWEEN_LEVELS

ROOT = Path(__file__).resolve().parents[1]
FIND_ROUTES = ROOT / "fast-game/target/release/find_routes"
FINISH_OTHERWISE = ROOT / "fast-game/target/release/finish_otherwise"
MOST_ROUTES_PLAYED_IN_THE_REAL_GAME = 12
"""Or more, to keep more arrivals than that."""
ROUTES_WANTED = 24
ROUNDS_TO_SCOUT = 1
FRAMES_OF_THE_ELEVATOR = 540
LONGEST_TRANSITION = 120
LONGEST_TRANSITION_THROUGH_A_PORTAL = 240
LONGEST_START_OF_THE_GAME = 60

type Route = Sequence[Hold]
type RouteFinder = Callable[[Level, str], Sequence[Route]]
type RouteFinisher = Callable[[LevelRoute], Sequence[Route]]
type EntranceDescription = Callable[[Entrance], str]
"""In the words of the fast game."""


class PlaysMoments(Protocol):
    def play_all(self, continuations: Sequence[Continuation]) -> list[Played]: ...
    def forget(self, moment: Moment) -> None: ...


class PlaysFromTheBeginning(Protocol):
    @property
    def beginning(self) -> Moment: ...
    def play(self, start: Moment, holds: Sequence[Hold]) -> Played: ...


class RouteRefusedByTheRealGame(Exception):
    pass


@dataclass(frozen=True)
class Arrival:
    """The real game just before the first frame of a level, and how it got there."""

    level: Level
    entrance: str
    moment: Moment
    frames: int
    routes: tuple[LevelRoute, ...]


@dataclass(frozen=True)
class Scouting:
    """A quick look at the next level from many arrivals, which only differ by their luck."""

    frames_expected: Callable[[Level, Sequence[str]], Sequence[float]]
    """From each entrance."""
    arrivals: int
    """All the ways to enter the level share them: each one keeps a copy of the real game in memory."""


def say_nothing(_: Arrival, __: Route) -> None:
    pass


def keep_its_end(route: LevelRoute) -> Sequence[Route]:
    return []


class Chain:
    def __init__(
        self,
        game: PlaysMoments,
        find_routes: RouteFinder,
        *,
        describe_entrance: EntranceDescription,
        arrivals_kept: int,
        finish_otherwise: RouteFinisher = keep_its_end,
        itinerary: Itinerary = WITHOUT_OBJECTS,
        scouting: Scouting | None = None,
        attempts_at_a_level: int = 1,
        on_refusal: Callable[[Arrival, Route], None] = say_nothing,
        levels_with_a_letter: Collection[Level] = (),
    ) -> None:
        """A search that tries something else each time may deserve several attempts.

        `on_refusal` receives the quickest route of a search when the real game refuses it: the fast game is wrong.
        """
        self._game = game
        self._find_routes = find_routes
        self._describe_entrance = describe_entrance
        self._arrivals_kept = arrivals_kept
        self._finish_otherwise = finish_otherwise
        self._itinerary = itinerary
        self._scouting = scouting
        self._attempts_at_a_level = attempts_at_a_level
        self._on_refusal = on_refusal
        self._levels_with_a_letter = levels_with_a_letter

    def play_until(
        self, level: Level, arrivals: Sequence[Arrival], on_progress: Callable[[Arrival], None] = lambda arrival: None
    ) -> list[Arrival]:
        """The quickest ways to arrive in a level, from the quickest one."""
        arrivals = list(arrivals)
        while arrivals[0].level != level:
            arrivals = self._play_one_level(arrivals)
            on_progress(arrivals[0])
        return arrivals

    def _play_one_level(self, arrivals: Sequence[Arrival]) -> list[Arrival]:
        scouting = self._scouting_after(arrivals[0].level)
        enough = math.ceil(scouting.arrivals / len(arrivals)) if scouting else self._arrivals_kept
        attempts = (self._search_from(arrivals, enough=enough) for _ in range(self._attempts_at_a_level))
        reached = next(filter(None, attempts), None)
        if not reached:
            raise RouteRefusedByTheRealGame(
                f"no route of level {arrivals[0].level} works in the real game from {arrivals[0].entrance}"
            )
        reached.sort(key=lambda arrival: arrival.frames)
        if scouting:
            reached = self._luckiest_first(reached, scouting)
        kept = [*reached[: self._arrivals_kept], *self._enter_elsewhere(reached[0], arrivals)]
        for dropped in [*arrivals, *reached[self._arrivals_kept :]]:
            self._game.forget(dropped.moment)
        return sorted(kept, key=lambda arrival: arrival.frames)

    def _search_from(self, arrivals: Sequence[Arrival], *, enough: int) -> list[Arrival]:
        return [
            next_arrival
            for arrival in arrivals
            for next_arrival in self._confirm(
                arrival,
                self._find_routes(arrival.level, self._with_its_errand(arrival.level, arrival.entrance)),
                enough=enough,
            )
        ]

    def _with_its_errand(self, level: Level, entrance: str) -> str:
        if not self._levels_with_a_letter:
            return entrance
        errand = "fetches letter" if level in self._levels_with_a_letter else "spares last_letter"
        return f"{entrance} {errand}"

    def _scouting_after(self, level: Level) -> Scouting | None:
        """Nobody leaves a level sooner than its umbrella comes, so luck does not matter there."""
        if level == LAST_LEVEL or self._itinerary.after(level) in self._itinerary.left_with_an_umbrella:
            return None
        return self._scouting

    def _luckiest_first(self, arrivals: Sequence[Arrival], scouting: Scouting) -> list[Arrival]:
        level = arrivals[0].level
        entrances = [self._with_its_errand(level, arrival.entrance) for arrival in arrivals]
        expected = scouting.frames_expected(level, entrances)
        ends = [arrival.frames + frames for arrival, frames in zip(arrivals, expected, strict=True)]
        return [arrivals[place] for place in sorted(range(len(arrivals)), key=ends.__getitem__)]

    def _enter_elsewhere(self, quickest: Arrival, before_the_level: Sequence[Arrival]) -> list[Arrival]:
        """The same route, but with other ends: Igor enters the next level at other places or with other dice."""
        *routes_before, route = quickest.routes
        start = next(arrival for arrival in before_the_level if arrival.routes == tuple(routes_before))
        errand = replace(route, entrance=self._with_its_errand(route.level, route.entrance))
        return self._play_up_to_the_next_level(start, self._finish_otherwise(errand))

    def _confirm(self, arrival: Arrival, routes: Sequence[Route], *, enough: int) -> list[Arrival]:
        """The first routes that work in the real game. The next ones are slower, so they are not played."""
        confirmed: list[Arrival] = []
        most_routes = max(MOST_ROUTES_PLAYED_IN_THE_REAL_GAME, enough)
        for next_ones in batched(routes[:most_routes], min(enough, MOST_ROUTES_PLAYED_IN_THE_REAL_GAME)):
            confirmed += self._play_up_to_the_next_level(arrival, next_ones)
            if len(confirmed) >= enough:
                break
        if routes and not any(next_arrival.routes[-1].holds == tuple(routes[0]) for next_arrival in confirmed):
            self._on_refusal(arrival, routes[0])
        return confirmed

    def _play_up_to_the_next_level(self, arrival: Arrival, routes: Sequence[Route]) -> list[Arrival]:
        next_level = self._itinerary.after(arrival.level)
        exits = []
        attempts = [Continuation(arrival.moment, route) for route in routes]
        for route, played in zip(routes, self._game.play_all(attempts), strict=True):
            if leaves_on_its_last_frame(route, played.pictures, arrival.level, next_level):
                exits.append((route, played))
            else:
                self._game.forget(played.end)

        if arrival.level == LAST_LEVEL:
            return [end_of_the_run(arrival, route, played.end) for route, played in exits]

        transition = Hold("", longest_transition_after(arrival.level, self._itinerary))
        probes = [Continuation(exit_play.end, [transition]) for _, exit_play in exits]
        entrances = []
        for (route, exit_play), probe in zip(exits, self._game.play_all(probes), strict=True):
            self._game.forget(probe.end)
            try:
                entrance = find_entrance(exit_play.pictures + probe.pictures, level=next_level)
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
                level=next_level,
                entrance=self._describe_entrance(entrance),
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


def longest_transition_after(level: Level, itinerary: Itinerary) -> int:
    through_a_portal = level in itinerary.left_by_a_portal
    return LONGEST_TRANSITION_THROUGH_A_PORTAL if through_a_portal else LONGEST_TRANSITION


def end_of_the_run(arrival: Arrival, route: Route, moment: Moment) -> Arrival:
    """The clock stops when Igor takes the elevator, but the film goes on until he is up."""
    last = LevelRoute(level=arrival.level, entrance=arrival.entrance, holds=tuple(route), wait=FRAMES_OF_THE_ELEVATOR)
    return Arrival(END_OF_THE_RUN, "", moment, arrival.frames + frames_of(route), (*arrival.routes, last))


def frames_of(route: Route) -> int:
    return sum(hold.frames for hold in route)


def leaves_on_its_last_frame(route: Route, pictures: Sequence[Picture], level: Level, next_level: Level) -> bool:
    frames = frames_of(route)
    return level_of(pictures[frames - 2]) == level and level_of(pictures[frames - 1]) == next_level


def read_routes(text: str) -> list[list[Hold]]:
    """Each line is: place of the entrance, number of frames, then holds such as LU*3."""
    return [[_read_hold(word) for word in line.split()[2:]] for line in text.splitlines()]


def _read_hold(word: str) -> Hold:
    keys, frames = word.split("*")
    return Hold(keys.replace("-", ""), int(frames))


def find_routes_with_the_fast_game(
    rounds: int,
    *,
    searches: int = 1,
    program: Path = FIND_ROUTES,
    itinerary: Itinerary = WITHOUT_OBJECTS,
    routes_wanted: int = ROUTES_WANTED,
) -> RouteFinder:
    """Each search soon keeps to its first idea: another one, with another seed, may have a better idea."""

    def search_once(level: Level, entrance: str, seed: int) -> list[Route]:
        effort = [str(rounds), str(routes_wanted), str(seed)]
        command = [str(program), str(level_file(level)), *effort, *luck_wanted_after(level, itinerary)]
        found = subprocess.run(command, input=entrance, capture_output=True, text=True, check=True)
        return list(read_routes(found.stdout))

    def find_routes(level: Level, entrance: str) -> list[Route]:
        routes = [route for seed in range(searches) for route in search_once(level, entrance, seed)]
        return sorted(routes, key=frames_of)

    return find_routes


def scout_with_the_fast_game(*, program: Path = FIND_ROUTES) -> Callable[[Level, Sequence[str]], Sequence[float]]:
    def frames_expected(level: Level, entrances: Sequence[str]) -> list[float]:
        command = [str(program), str(level_file(level)), str(ROUNDS_TO_SCOUT), "1"]
        found = subprocess.run(command, input="\n".join(entrances), capture_output=True, text=True, check=True)
        frames = {int(place): float(count) for place, count, *_ in map(str.split, found.stdout.splitlines())}
        return [frames.get(place, math.inf) for place in range(len(entrances))]

    return frames_expected


def luck_wanted_after(level: Level, itinerary: Itinerary) -> list[str]:
    """The next level, and how many levels its umbrella must skip."""
    if level == LAST_LEVEL:
        return []
    next_level = itinerary.after(level)
    levels_to_skip = itinerary.levels_to_skip_from(next_level)
    return [str(level_file(next_level)), ",".join(map(str, levels_to_skip))] if levels_to_skip else []


def finish_otherwise_with_the_fast_game(
    finishes: int, *, program: Path = FINISH_OTHERWISE, level_file: Callable[[Level], Path | None] = level_file
) -> RouteFinisher:
    def finish_otherwise(route: LevelRoute) -> list[Route]:
        command = [str(program), str(level_file(route.level)), str(finishes)]
        known = f"{route.entrance}\n{' '.join(f'{hold.keys or "-"}*{hold.frames}' for hold in route.holds)}"
        found = subprocess.run(command, input=known, capture_output=True, text=True, check=True)
        return list(read_routes(found.stdout))

    return finish_otherwise


def arrive_from_the_menu(
    game: PlaysFromTheBeginning, *, level: Level, describe_entrance: EntranceDescription
) -> Arrival:
    """The game loads its first level, then lets Igor move."""
    loading = game.play(game.beginning, [Hold("", LONGEST_START_OF_THE_GAME)]).pictures
    entrance = find_entrance(loading, level=level)
    frames = entrance.frames_before_the_level
    moment = game.play(game.beginning, [Hold("", frames)]).end
    return Arrival(level, describe_entrance(entrance) + STARTS_THE_GAME, moment, frames, routes=())


def arrive_after(
    game: PlaysFromTheBeginning,
    known: Sequence[LevelRoute],
    *,
    describe_entrance: EntranceDescription,
    itinerary: Itinerary,
) -> Arrival:
    """Plays the first levels again, in one go."""
    before = game.play(game.beginning, keys_of(known))
    first_frame = game.play(before.end, [Hold("", 1)])
    pictures = [*before.pictures, *first_frame.pictures]
    level = itinerary.after(known[-1].level)
    entrance = find_entrance(pictures, level=level)
    if entrance.frames_before_the_level != len(before.pictures):
        raise RouteRefusedByTheRealGame(f"the known levels do not lead to the first frame of level {level}")
    return Arrival(level, describe_entrance(entrance), before.end, len(before.pictures), tuple(known))


def main(
    first_level: Level,
    last_level: Level,
    rounds: int,
    arrivals_kept: int,
    route_file: Path,
    other_entrances: int,
    searches: int,
    arrivals_scouted: int,
    letters_from: Sequence[Level],
) -> None:
    run = read_run(route_file)
    itinerary = itinerary_of(run.options)
    known = [route for route in run.levels if route.level in itinerary.before(first_level)]
    describe = partial(describe_entrance, options=run.options)

    def tell(arrival: Arrival) -> None:
        last = arrival.routes[-1]
        print(f"level {last.level}: {last.frames} frames, {arrival.frames} since the start", flush=True)
        write_run(Run(run.options, run.time_of_the_first_roll, arrival.routes), route_file)

    with RealGame(
        prepare(run.options), watched=WATCHED_BETWEEN_LEVELS, time_of_the_first_roll=run.time_of_the_first_roll
    ) as game:
        chain = Chain(
            game,
            find_routes_with_the_fast_game(
                rounds,
                searches=searches,
                itinerary=itinerary,
                routes_wanted=max(ROUTES_WANTED, arrivals_kept, arrivals_scouted),
            ),
            describe_entrance=describe,
            arrivals_kept=arrivals_kept,
            finish_otherwise=finish_otherwise_with_the_fast_game(other_entrances),
            itinerary=itinerary,
            scouting=Scouting(scout_with_the_fast_game(), arrivals_scouted) if arrivals_scouted else None,
            levels_with_a_letter=letters_from,
        )
        start = arrive_after(game, known, describe_entrance=describe, itinerary=itinerary)
        chain.play_until(itinerary.after(last_level), [start], tell)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("first_level", type=read_level)
    parser.add_argument("last_level", type=read_level)
    parser.add_argument("rounds", type=int)
    parser.add_argument("arrivals_kept", type=int)
    parser.add_argument("route_file", type=Path)
    parser.add_argument(
        "--other-entrances",
        type=int,
        default=0,
        help="how many other ends of a level to try, so that Igor enters the next one elsewhere",
    )
    parser.add_argument("--searches", type=int, default=1, help="how many times to search from each entrance")
    parser.add_argument(
        "--arrivals-scouted",
        type=int,
        default=0,
        help="from how many arrivals to have a quick look at the next level, to keep the luckiest ones",
    )
    parser.add_argument(
        "--letters-from",
        type=read_level,
        nargs="*",
        default=[],
        help="the levels where Igor must take a letter of CRISTAL that he does not have yet",
    )
    main(**vars(parser.parse_args()))
