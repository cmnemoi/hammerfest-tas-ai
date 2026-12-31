"""Explore two consecutive levels from a recorded run. See research/routes-x100.md."""

from dataclasses import dataclass
from itertools import batched, groupby

from chain import LONGEST_TRANSITION
from entrance import NeverEntered, describe_entrance, find_entrance
from real_game import CONTINUATIONS_AT_ONCE, Continuation, Hold
from run import LevelRoute, first_frames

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
                    if picture["level"] != route.level:
                        if picture["level"] == route.level + 1:
                            crossings[tuple(first_frames(tail, frame))] = None
                        break
            # Release the keys at the actual crossing, even if the trial ran longer.
            probes = [Continuation(checkpoint, [*tail, Hold("", LONGEST_TRANSITION)]) for tail in crossings]
            for tail, played in zip(crossings, game.play_all(probes), strict=True):
                game.forget(played.end)
                try:
                    entry = find_entrance(played.pictures, level=route.level + 1)
                except NeverEntered:
                    continue
                wait = entry.frames_before_the_level - sum(hold.frames for hold in tail)
                part = LevelRoute(route.level, route.entrance, (*prefix, *tail), wait)
                options = route.entrance.split(" options ")[1].split()[0].split(",")
                found.append(Candidate(part, describe_entrance(entry, options)))
    finally:
        game.forget(checkpoint)
    return diverse(found, limit=len(found))
