"""Explore two consecutive levels from a recorded run. See research/routes-x100.md."""

import argparse
import json
from dataclasses import dataclass
from functools import partial
from itertools import batched, groupby
from pathlib import Path
from time import perf_counter

from chain import LONGEST_TRANSITION, Arrival, Chain, RouteRefusedByTheRealGame, find_routes_with_the_fast_game
from entrance import NeverEntered, describe_entrance, find_entrance
from game_files import prepare
from levels import level_after, level_of
from real_game import CONTINUATIONS_AT_ONCE, Continuation, Hold, RealGame
from run import ROUTE, LevelRoute, Run, check_run, first_frames, keys_of, read_run, write_run
from scene import WATCHED_BETWEEN_LEVELS

FINISHES = ("", "L", "R", "D", "LD", "RD", "S", "LS", "RS", "US", "UD", "LU", "RU")


@dataclass(frozen=True)
class Candidate:
    route: LevelRoute
    entrance: str

    def total(self, next_frames):
        return self.route.frames + self.route.wait + next_frames


def diverse(candidates, limit):
    """Keep the cheapest path to each exact entrance, alternating horizontal columns."""
    unique = {}
    for candidate in sorted(candidates, key=lambda one: one.total(0)):
        unique.setdefault(candidate.entrance, candidate)
    columns = {}
    ranked = []
    for candidate in unique.values():
        column = int(float(candidate.entrance.split(" igor ")[1].split()[0]) // 20)
        ranked.append((columns.get(column, 0), candidate))
        columns[column] = columns.get(column, 0) + 1
    return [candidate for _, candidate in sorted(ranked, key=lambda pair: pair[0])[:limit]]


def variants(holds, window, slack):
    keys = [hold.keys for hold in holds for _ in range(hold.frames)]
    if not 0 < window < len(keys) or slack < 0:
        raise ValueError("keep a nonempty prefix and a positive window, with nonnegative slack")
    prefix = first_frames(holds, len(keys) - window)
    tail = keys[-window:] + [keys[-1]] * slack
    choices = dict.fromkeys([_holds(tail)])
    for frame in reversed(range(window)):
        for action in FINISHES:
            choices[_holds(tail[:frame] + [action] * (len(tail) - frame))] = None
    return prefix, list(choices)


def _holds(keys):
    return tuple(Hold(key, len(list(group))) for key, group in groupby(keys))


def discover(game, start, route, window, slack):
    prefix, tails = variants(route.holds, window, slack)
    checkpoint = game.play_all([Continuation(start, prefix)])[0].end
    found = []
    try:
        for batch in batched(tails, CONTINUATIONS_AT_ONCE):
            attempts = game.play_all([Continuation(checkpoint, tail) for tail in batch])
            crossings = {}
            for tail, played in zip(batch, attempts, strict=True):
                game.forget(played.end)
                for frame, picture in enumerate(played.pictures, start=1):
                    if level_of(picture) != route.level:
                        if level_of(picture) == level_after(route.level):
                            crossings[tuple(first_frames(tail, frame))] = None
                        break
            # Release the keys at the actual crossing, even if the trial ran longer.
            probes = [Continuation(checkpoint, [*tail, Hold("", LONGEST_TRANSITION)]) for tail in crossings]
            for tail, played in zip(crossings, game.play_all(probes), strict=True):
                game.forget(played.end)
                try:
                    entry = find_entrance(played.pictures, level=level_after(route.level))
                except NeverEntered:
                    continue
                wait = entry.frames_before_the_level - sum(hold.frames for hold in tail)
                part = LevelRoute(route.level, route.entrance, (*prefix, *tail), wait)
                options = route.entrance.split(" options ")[1].split()[0].split(",")
                found.append(Candidate(part, describe_entrance(entry, options)))
    finally:
        game.forget(checkpoint)
    return diverse(found, limit=len(found))


def duration(pair):
    return sum(part.frames + part.wait for part in pair)


def race(candidates, baseline, finish, finalists, rounds):
    best = baseline
    ranked = []
    for candidate in candidates:
        next_level = finish(candidate, 1)
        if next_level is None:
            continue
        pair = (candidate.route, next_level)
        ranked.append((duration(pair), candidate))
        if duration(pair) < duration(best):
            best = pair
    if rounds > 1:
        for _, candidate in sorted(ranked, key=lambda score: score[0])[:finalists]:
            next_level = finish(candidate, rounds)
            if next_level and duration((candidate.route, next_level)) < duration(best):
                best = (candidate.route, next_level)
    return best


def finish_in_game(game, start, options, candidate, rounds):
    route = candidate.route
    following = level_after(route.level)
    finder = find_routes_with_the_fast_game(rounds)
    describe = partial(describe_entrance, options=options)
    chain = Chain(game, finder, describe_entrance=describe, arrivals_kept=1)
    moment = game.play(start, keys_of([route])).end
    arrival = Arrival(following, candidate.entrance, moment, route.frames + route.wait, (route,))
    try:
        winner = chain.play_until(level_after(following), [arrival])[0]
    except RouteRefusedByTheRealGame:
        game.forget(moment)
        return None
    game.forget(winner.moment)
    return winner.routes[-1]


def report(**measurements):
    print(json.dumps(measurements), flush=True)


def experiment(args):
    run = read_run(ROUTE)
    index = next(place for place, route in enumerate(run.levels) if route.level == args.level)
    prefix = run.levels[:index]
    first, second = run.levels[index : index + 2]
    baseline = (first, second)
    window, slack = 40, 20
    head, tails = variants(first.holds, window, slack)
    shared = sum(hold.frames for hold in head)
    report(
        level=args.level,
        variants=len(tails),
        full=len(tails) * (first.frames + slack),
        shared=shared + len(tails) * (window + slack),
        baseline=duration(baseline),
    )
    if args.dry_run:
        return
    started = perf_counter()
    with RealGame(
        prepare(run.options), watched=WATCHED_BETWEEN_LEVELS, time_of_the_first_roll=run.time_of_the_first_roll
    ) as game:
        played = game.play(game.beginning, keys_of(prefix))
        check_run(prefix, played.pictures)
        candidates = discover(game, played.end, first, window, slack)
        original = Candidate(first, second.entrance)
        alternatives = [one for one in candidates if one.entrance != original.entrance]
        selected = [original, *alternatives[: args.limit - 1]]
        report(distinct=len(candidates), selected=len(selected))

        def finish(candidate, rounds):
            before = perf_counter()
            last = finish_in_game(game, played.end, run.options, candidate, rounds)
            report(
                entrance=candidate.entrance,
                first=candidate.route.frames,
                rounds=rounds,
                second=last.frames if last else None,
                seconds=perf_counter() - before,
                total=duration((candidate.route, last)) if last else None,
            )
            return last

        best = race(selected, baseline, finish, finalists=5, rounds=args.rounds)
        game.forget(played.end)
        candidate_run = Run(run.options, run.time_of_the_first_roll, prefix + best)
        replay = game.play(game.beginning, keys_of(candidate_run.levels))
        check_run(candidate_run.levels, replay.pictures)
        game.forget(replay.end)
    report(best=duration(best), saved=duration(baseline) - duration(best), elapsed=perf_counter() - started)
    if duration(best) < duration(baseline):
        output = Path("build") / f"pair-{first.level}-{second.level}.json"
        if not output.exists() or duration(best) < duration(read_run(output).levels[-2:]):
            write_run(candidate_run, output)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("level", type=int, choices=(12, 16))
    parser.add_argument("--dry-run", action="store_true")
    parser.add_argument("--limit", type=int, default=50)
    parser.add_argument("--rounds", type=int, default=3)
    arguments = parser.parse_args()
    if min(arguments.limit, arguments.rounds) < 1:
        parser.error("limit and rounds must be positive")
    experiment(arguments)
