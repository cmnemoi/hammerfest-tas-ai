"""The levels of the game, in the files of Eternalfest, and the order in which the run plays them."""

import re
from collections import Counter
from collections.abc import Sequence
from dataclasses import dataclass
from itertools import pairwise
from pathlib import Path

from real_game import Picture, Value

LEVELS = Path(__file__).resolve().parents[1] / "hammerfest-tas/games/hammerfest-deluxe/src/levels"

type Level = int | str
"""The players name a level of another dimension after the level that leads there."""

CAVE_OF_NAUSEA: Level = "97.0"
SMALL_BONUS_ROOM: Level = "6.0"
EMPTY_LEVEL: Level = "6.1"
"""Whoever falls out of the bonus room goes through it, and lands in the next contrée."""
DIFFILAND: tuple[Level, ...] = ("82.0", "82.1", "82.2", "82.3", "82.4")
LAST_LEVEL: Level = 103
END_OF_THE_RUN: Level = 104
BOSS_LEVELS = (*range(30, 101, 10), 101)
"""No umbrella goes past them."""

CELL_SIZE = 20
MAIN_DIMENSION = 0
NAMES_IN_THE_OTHER_DIMENSIONS: dict[tuple[int, int], Level] = {
    (1, 34): SMALL_BONUS_ROOM,
    (1, 35): EMPTY_LEVEL,
    **{(1, number): name for number, name in enumerate(DIFFILAND, start=36)},
    (1, 126): CAVE_OF_NAUSEA,
}
FILES_OF_THE_OTHER_DIMENSIONS = {
    SMALL_BONUS_ROOM: "deepnight/Dimension 06 - Petite salle bonus/level033.lvl",
    **{name: f"deepnight/Dimension 82 - Diffiland/level{number:03}.lvl" for number, name in enumerate(DIFFILAND, 35)},
    CAVE_OF_NAUSEA: "deepnight/Dimension 97 - Caverne de la nausee/level125.lvl",
}


def level_file(level: Level) -> Path:
    if level == EMPTY_LEVEL:
        return Path(__file__).with_name("empty_level.lvl")
    return LEVELS / FILES_OF_THE_OTHER_DIMENSIONS.get(level, f"adventure/level{level:03}.lvl")


def gives_items(level: Level) -> bool:
    """Levels 30, 40, 50… have no place for the letters of CRYSTAL and the other items."""
    return "<effet " in level_file(level).read_text(encoding="utf-8")


def place_in_front_of_the_portal(level: Level) -> tuple[float, float]:
    """Where Igor appears when he comes through a portal, just above the ground of the cell."""
    place = re.search(r'<player [^>]*x="([\d.]+)" y="([\d.]+)"', level_file(level).read_text(encoding="utf-8"))
    if not place:
        raise ValueError(f"nobody can come to level {level} through a portal")
    column, row = map(float, place.groups())
    return column * CELL_SIZE + CELL_SIZE / 2, (row + 1) * CELL_SIZE - 1


def read_level(name: str) -> Level:
    return int(name) if name.isdigit() else name


def place_in_the_game(level: Level) -> tuple[int, int]:
    """The dimension of a level, and its number there."""
    places = {name: place for place, name in NAMES_IN_THE_OTHER_DIMENSIONS.items()}
    return places.get(level) or (MAIN_DIMENSION, int(level))


def is_in_another_dimension(level: Level) -> bool:
    dimension, _ = place_in_the_game(level)
    return dimension != MAIN_DIMENSION


@dataclass(frozen=True)
class Itinerary:
    """The levels that a run plays, and how Igor leaves those that he does not leave by the bottom."""

    levels: tuple[Level, ...]
    left_by_a_portal: tuple[Level, ...] = ()
    left_by_the_left: tuple[Level, ...] = ()
    """Whoever falls there finds an umbrella in the next level, and skips it."""
    left_with_an_umbrella: tuple[Level, ...] = ()

    def after(self, level: Level) -> Level:
        return dict(pairwise(self.levels))[level]

    def before(self, level: Level) -> tuple[Level, ...]:
        return self.levels[: self.levels.index(level)]

    def levels_to_skip_from(self, level: Level) -> tuple[int, ...]:
        """What the umbrella of this level must do: several of them may lead to the same boss."""
        if level not in self.left_with_an_umbrella:
            return ()
        return tuple(
            skipped for skipped in LEVELS_SKIPPED_BY_UMBRELLAS if _level_reached(level, skipped) == self.after(level)
        )


def _level_reached(level: Level, skipped: int) -> Level:
    """An umbrella stops at the next boss, or at the last level of the contrée."""
    if level in DIFFILAND:
        return DIFFILAND[min(DIFFILAND.index(level) + skipped, len(DIFFILAND) - 1)]
    next_boss = min(boss for boss in BOSS_LEVELS if boss > int(level))
    return min(int(level) + skipped, next_boss)


LEVELS_SKIPPED_BY_UMBRELLAS = (1, 2, 3)
"""By the red, the blue and the green ones."""
WITHOUT_OBJECTS = Itinerary(
    (0, *range(10, 98), CAVE_OF_NAUSEA, *range(99, 105)),
    left_by_a_portal=(97, CAVE_OF_NAUSEA),
    left_by_the_left=(81,),
)
"""A warp leads from level 0 to level 10, and the cave of nausea replaces level 98."""
_FROM_UMBRELLA_TO_UMBRELLA = (*range(10, 30, 3), *(ten + unit for ten in range(30, 100, 10) for unit in (1, 4, 7)))
WITH_UMBRELLAS = Itinerary(
    (0, *sorted({*_FROM_UMBRELLA_TO_UMBRELLA, *BOSS_LEVELS}), *range(102, 105)),
    left_with_an_umbrella=_FROM_UMBRELLA_TO_UMBRELLA,
)
"""Green umbrellas from boss to boss: the bosses have no place for objects."""
THROUGH_DIFFILAND = Itinerary(
    (
        *(0, 1, 2, 5, 6, SMALL_BONUS_ROOM, EMPTY_LEVEL, "82.0", "82.3", "82.4"),
        *(83, 86, 89, 90, 91, 94, 97),
        *range(100, 105),
    ),
    left_by_a_portal=(6, "82.4"),
    left_with_an_umbrella=(2, "82.0", "82.3", 83, 86, 91, 94, 97),
)
"""Only unstable explosives can throw Igor through the ceiling of the bonus room."""


def itinerary_of(options: Sequence[str]) -> Itinerary:
    if "bombexpert" in options:
        return THROUGH_DIFFILAND
    return WITHOUT_OBJECTS if "noeffect" in options else WITH_UMBRELLAS


def level_after(level: Level) -> Level:
    return WITHOUT_OBJECTS.after(level)


def level_of(picture: Picture) -> Level | None:
    """Igor has left a level as soon as a portal takes him, or the elevator of the last one."""
    if picture.get("cycles_before_the_credits"):
        return END_OF_THE_RUN
    if picture.get("level_behind_the_portal") is not None:
        return _name_of(picture["dimension_behind_the_portal"], picture["level_behind_the_portal"])
    return _name_of(picture.get("dimension"), picture["level"])


def _name_of(dimension: Value, number: Value) -> Level | None:
    if number is None:
        return None
    place = int(dimension or MAIN_DIMENSION), int(number)
    return NAMES_IN_THE_OTHER_DIMENSIONS.get(place, place[1])


ENEMY = re.compile(r'<bad id="(?:bad|fruit)_(\w+)".*? x="(\d+)\.\d+" y="(\d+)\.\d+"')
"""The official levels name a cherry `bad_cerise`, and those of the players name it `fruit_cerise`."""
ENGLISH_NAMES = {
    "cerise": "cherry",
    "pomme": "apple",
    "banane": "banana",
    "citron": "lemon",
    "bombe": "walking bomb",
    "poire": "pear",
    "abricot2": "small apricot",
    "abricot": "apricot",
    "fraise": "strawberry",
    "framboise": "raspberry",
    "baleine": "whale",
    "ananas": "pineapple",
    "scie": "saw",
    "bombino": "walking bomb",
    "bondissante": "whale",
    "blob": "crawler",
}
SPEARS = ("spear", "pic")
"""They never move and never die."""

type Tile = tuple[int, int]


def enemies_of(file: Path) -> dict[Tile, str]:
    """Their names, by the tile where they start. Those of the same kind have a number."""
    found = [
        (ENGLISH_NAMES.get(kind, kind), (int(column), int(row)))
        for kind, column, row in ENEMY.findall(file.read_text(encoding="utf-8"))
        if kind not in SPEARS
    ]
    how_many = Counter(kind for kind, _ in found)
    seen: Counter[str] = Counter()
    names = {}
    for kind, tile in found:
        seen[kind] += 1
        names[tile] = kind if how_many[kind] == 1 else f"{kind} {seen[kind]}"
    return names
