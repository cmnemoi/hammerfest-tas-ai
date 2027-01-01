"""What a level inherits from the one before it."""

from collections.abc import Sequence
from dataclasses import dataclass, replace
from itertools import pairwise

from levels import (
    Level,
    gives_items,
    is_in_another_dimension,
    itinerary_of,
    level_of,
    place_in_front_of_the_portal,
)
from real_game import Picture, Value
from scene import describe_the_letters

ROLLS_FOR_THE_ITEMS = 4
ROLLS_FOR_THE_WARP = 1
CYCLES_TO_RECOVER_FROM_A_PORTAL = 19.2
LEVEL_AFTER_THE_WARP = 10
LIVES_OF_THE_OFFICIAL_GAME = 6
LEAVES_WITH_AN_UMBRELLA = " leaves_by umbrella"
LEAVES_THROUGH_A_PORTAL = " leaves_by portal"
STARTS_THE_GAME = " starts_the_game"


class NeverEntered(Exception):
    pass


@dataclass(frozen=True)
class Entrance:
    level: Level
    frames_before_the_level: int
    exit_from_the_previous_level: Picture
    just_before_the_level: Picture
    is_through_a_portal: bool


def find_entrance(pictures: Sequence[Picture], *, level: Level) -> Entrance:
    """Looks for the first frame that the level plays: the game is locked until then."""
    exit_from_the_previous_level = pictures[0]
    for frames, (before, after) in enumerate(pairwise(pictures), start=1):
        if level_of(before) != level or not before["is_locked"]:
            exit_from_the_previous_level = after
        if level_of(after) == level and before["is_locked"] and not after["is_locked"]:
            is_through_a_portal = any(_shows_a_portal_to(level, picture) for picture in pictures[:frames])
            return Entrance(level, frames, exit_from_the_previous_level, before, is_through_a_portal)
    raise NeverEntered(f"level {level} has not started after {len(pictures)} frames")


def _shows_a_portal_to(level: Level, picture: Picture) -> bool:
    return level_of(picture) == level and picture.get("level_behind_the_portal") is not None


def describe_entrance(entrance: Entrance, options: Sequence[str]) -> str:
    rolls = ROLLS_FOR_THE_ITEMS if gives_items(entrance.level) else 0
    if entrance.level == LEVEL_AFTER_THE_WARP:
        rolls += ROLLS_FOR_THE_WARP
    if entrance.is_through_a_portal:
        entrance = _in_front_of_the_portal(entrance)
    arrival = describe_arrival(
        entrance, options, level=str(entrance.level), letters=letters_to_draw(entrance), rolls=rolls
    )
    cycles_to_recover = _cycles_before_igor_recovers(entrance)
    if cycles_to_recover:
        arrival += f" knocked {cycles_to_recover}"
    lives = entrance.just_before_the_level.get("lives")
    if lives is not None and lives != LIVES_OF_THE_OFFICIAL_GAME:
        arrival += f" lives {lives:.0f}"
    level_left = entrance.just_before_the_level.get("level_of_the_main_dimension")
    if is_in_another_dimension(entrance.level) and level_left is not None:
        arrival += f" main_level {level_left:.0f}"
    itinerary = itinerary_of(options)
    if entrance.level in itinerary.left_by_a_portal:
        arrival += LEAVES_THROUGH_A_PORTAL
    if entrance.level in itinerary.left_by_the_left:
        arrival += " leaves_by left"
    if entrance.level in itinerary.left_with_an_umbrella:
        arrival += LEAVES_WITH_AN_UMBRELLA
    return arrival


def _cycles_before_igor_recovers(entrance: Entrance) -> Value:
    """Igor keeps his dizziness from one level to the next one."""
    if entrance.is_through_a_portal:
        return CYCLES_TO_RECOVER_FROM_A_PORTAL
    before = entrance.just_before_the_level
    return before["igor_knock_left"] if before.get("igor_is_knocked") else 0.0


def _in_front_of_the_portal(entrance: Entrance) -> Entrance:
    """The game only moves Igor there during the first frame of the level."""
    x, y = place_in_front_of_the_portal(entrance.level)
    moved = {"igor_x": x, "igor_y": y, "igor_speed_x": 0.0, "igor_fall_start": None}
    before = entrance.just_before_the_level | moved | {"igor_shield": 0.0}
    return replace(entrance, just_before_the_level=before)


def describe_arrival(entrance: Entrance, options: Sequence[str], *, level: str, letters: int, rolls: int) -> str:
    before = entrance.just_before_the_level
    return (
        f"level {level}"
        f" options {','.join(options) or '-'}"
        f" igor {before['igor_x']} {before['igor_y']}"
        f" speed {before['igor_speed_x']} {before['igor_speed_y']}"
        f" facing {before['igor_direction']}"
        f" falling_from {'-' if before['igor_fall_start'] is None else before['igor_fall_start']}"
        f" shield {_or_zero(before['igor_shield'])}"
        f" cycles {before['cycles_per_frame']}"
        f" friction {entrance.exit_from_the_previous_level['cycles_per_frame']}"
        f" dice {before['dice']}"
        f" letters {letters}"
        f" rolls {rolls}"
        f" shake {' '.join(str(_or_zero(before[f'shake_{part}'])) for part in ('left', 'power', 'total'))}"
        f"{describe_the_locked_keys(before)}"
        f"{' '.join(['', *describe_the_letters(before)])}"
    )


def describe_the_locked_keys(picture: Picture) -> str:
    """The game ignores a key held since the previous level, until Igor is in the screen and the key is released."""
    symbols = [symbol for symbol, key in (("D", "down"), ("S", "bomb")) if picture[f"is_{key}_key_locked"]]
    return f" locked_keys {''.join(symbols)}" if symbols else ""


def letters_to_draw(entrance: Entrance) -> int:
    """The letters of CRISTAL that the level may give: more of them after many enemies died of the same bomb."""
    if not gives_items(entrance.level):
        return 0
    return max(1, int(_or_zero(entrance.just_before_the_level["best_combo"])))


def _or_zero(value: Value) -> Value:
    """A counter that the game has not used yet does not exist."""
    return 0.0 if value is None else value
