"""Tells in words what happens in the real game, for the people who read the keys of a run."""

from collections.abc import Iterator, Mapping, Sequence
from dataclasses import dataclass
from itertools import pairwise

from levels import Tile
from real_game import Hold, Picture, Value
from scene import GAME, IGOR, MOST_BOMBS, MOST_ENEMIES, WATCHED

COUNTERS = f"{GAME}::statsMan::stats"
WATCHED_FOR_THE_STORY = {
    **WATCHED,
    "score": f"{IGOR}::score",
    "bombs_kicked": f"{COUNTERS}::2::current",
    "bombs_dropped": f"{COUNTERS}::3::current",
}
PIXELS_PER_TILE = 20
FEWEST_POINTS_TOLD = 10_000
NEWCOMER = "another enemy"
WHEN_IT_ENDS = {"frozen": "thawed", "knocked": "awake"}

type EnemyNumber = Value


@dataclass(frozen=True)
class Enemy:
    tile: Tile
    state: str


def tell_story(
    before: Picture, pictures: Sequence[Picture], holds: Sequence[Hold], names_by_tile: Mapping[Tile, str]
) -> dict[int, list[str]]:
    """What happens at each frame. `before` is the picture just before the first one."""
    keys_of_each_frame = [hold.keys for hold in holds for _ in range(hold.frames)]
    names = _names_of(_enemies_in(before), names_by_tile)
    story = {}
    for frame, ((last, now), keys) in enumerate(zip(pairwise([before, *pictures]), keys_of_each_frame, strict=True)):
        events = [*_bombs_of_igor(last, now, keys), *_explosions(last, now), *_enemies(last, now, names, names_by_tile)]
        events += _what_happens_to_igor(last, now)
        if events:
            story[frame] = events
    return story


def _bombs_of_igor(last: Picture, now: Picture, keys: str) -> Iterator[str]:
    dropped, kicked = (_gained(last, now, counter) > 0 for counter in ("bombs_dropped", "bombs_kicked"))
    if dropped:
        column, row = _tiles_of_the_bombs(now)[-1]
        yield f"{'throws a bomb from' if kicked else 'drops a bomb at'} ({column}, {row})"
    elif kicked:
        yield "kicks a bomb" if "S" in keys else "kicks a bomb up"


def _explosions(last: Picture, now: Picture) -> Iterator[str]:
    exploding, already_exploding = (
        sum(bool(picture[f"bomb_{place}_is_exploding"]) for place in range(MOST_BOMBS)) for picture in (now, last)
    )
    count = exploding - already_exploding
    if count > 0:
        yield "a bomb explodes" if count == 1 else f"{count} bombs explode"


def _names_of(enemies: Mapping[EnemyNumber, Enemy], names_by_tile: Mapping[Tile, str]) -> dict[EnemyNumber, str]:
    return {number: names_by_tile.get(enemy.tile, NEWCOMER) for number, enemy in enemies.items()}


def _enemies(
    last: Picture, now: Picture, names: dict[EnemyNumber, str], names_by_tile: Mapping[Tile, str]
) -> Iterator[str]:
    """It adds the names of those that have just come."""
    enemies_before, enemies_now = _enemies_in(last), _enemies_in(now)
    newcomers = {number: enemy for number, enemy in enemies_now.items() if number not in names}
    names_by_event: dict[str, list[str]] = {}
    for number, enemy in enemies_before.items():
        event = _what_happens_to(enemy, enemies_now.get(number))
        if event == "dead" and names[number].startswith("litchi") and newcomers:
            event = "without its shell"
            names[newcomers.popitem()[0]] = names[number]
        if event:
            names_by_event.setdefault(event, []).append(names[number])
    names |= _names_of(newcomers, names_by_tile)
    for event, concerned in names_by_event.items():
        yield f"{event}: {', '.join(concerned)}"


def _what_happens_to(enemy: Enemy, later: Enemy | None) -> str | None:
    state = later.state if later else "dead"
    if state == enemy.state or enemy.state == "dead":
        return None
    return WHEN_IT_ENDS[enemy.state] if state == "healthy" else state


def _what_happens_to_igor(last: Picture, now: Picture) -> Iterator[str]:
    points = _gained(last, now, "score")
    if points >= FEWEST_POINTS_TOLD:
        yield f"earns {points:,.0f} points"
    if _gained(last, now, "lives") < 0:
        yield "Igor loses a life"


def _gained(last: Picture, now: Picture, counter: str) -> float:
    return float(now[counter] or 0) - float(last[counter] or 0)


def _enemies_in(picture: Picture) -> dict[EnemyNumber, Enemy]:
    places = [place for place in range(MOST_ENEMIES) if picture[f"enemy_{place}_number"] is not None]
    return {
        picture[f"enemy_{place}_number"]: Enemy(_tile(picture, f"enemy_{place}"), _state(picture, f"enemy_{place}"))
        for place in places
    }


def _state(picture: Picture, enemy: str) -> str:
    if picture[f"{enemy}_is_dying"]:
        return "dead"
    return next((state for state in WHEN_IT_ENDS if picture[f"{enemy}_is_{state}"]), "healthy")


def _tiles_of_the_bombs(picture: Picture) -> list[Tile]:
    return [_tile(picture, f"bomb_{place}") for place in range(MOST_BOMBS) if picture[f"bomb_{place}_x"] is not None]


def _tile(picture: Picture, name: str) -> Tile:
    """What stands on the floor has its feet at the top of the tile below."""
    left, feet = float(picture[f"{name}_x"] or 0), float(picture[f"{name}_y"] or 0)
    return int(left // PIXELS_PER_TILE), int((feet - 1) // PIXELS_PER_TILE)
