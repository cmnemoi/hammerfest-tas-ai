"""Chooses where to leave each level, looking at the whole route instead of one level at a time."""

from collections.abc import Hashable
from dataclasses import dataclass
from itertools import groupby

Zone = Hashable


class NoRoute(Exception):
    """No passage links the arrival of Igor to the end of the last level."""


@dataclass(frozen=True)
class Passage:
    """The best known time of a level, for one place of entry and one place of exit."""

    level: int
    entry: Zone
    exit: Zone
    seconds: float


Route = list[Passage]


def best_route(passages: list[Passage], start: Zone) -> Route:
    routes_by_exit: dict[Zone, Route] = {start: []}
    in_order = sorted(passages, key=lambda passage: passage.level)
    for _, choices in groupby(in_order, key=lambda passage: passage.level):
        routes_by_exit = extend(routes_by_exit, list(choices))
    if not routes_by_exit:
        raise NoRoute
    return min(routes_by_exit.values(), key=duration)


def extend(routes_by_exit: dict[Zone, Route], choices: list[Passage]) -> dict[Zone, Route]:
    """Keeps the fastest route to each exit: how Igor got there no longer matters."""
    longer: dict[Zone, Route] = {}
    for passage in choices:
        if passage.entry not in routes_by_exit:
            continue
        route = [*routes_by_exit[passage.entry], passage]
        if passage.exit not in longer or duration(route) < duration(longer[passage.exit]):
            longer[passage.exit] = route
    return longer


def duration(route: Route) -> float:
    return sum(passage.seconds for passage in route)
