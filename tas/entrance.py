"""What a level inherits from the one before it."""

from collections.abc import Sequence
from dataclasses import dataclass
from itertools import pairwise

from real_game import Picture

ROLLS_FOR_THE_ITEMS = 4
ROLLS_FOR_THE_WARP = 1
LEVEL_AFTER_THE_WARP = 10


class NeverEntered(Exception):
    pass


@dataclass(frozen=True)
class Entrance:
    level: int
    frames_before_the_level: int
    exit_from_the_previous_level: Picture
    just_before_the_level: Picture


def find_entrance(pictures: Sequence[Picture], *, level: int) -> Entrance:
    """Looks for the first frame where the enemies of the level are there."""
    exit_from_the_previous_level = pictures[0]
    for frames, (before, after) in enumerate(pairwise(pictures), start=1):
        if before["level"] != level:
            exit_from_the_previous_level = after
        if after["level"] == level and after["enemies"] and not before["enemies"]:
            return Entrance(level, frames, exit_from_the_previous_level, before)
    raise NeverEntered(f"level {level} has not started after {len(pictures)} frames")


def describe_entrance(entrance: Entrance) -> str:
    before = entrance.just_before_the_level
    rolls = ROLLS_FOR_THE_ITEMS + (ROLLS_FOR_THE_WARP if entrance.level == LEVEL_AFTER_THE_WARP else 0)
    return (
        f"level {entrance.level}"
        f" igor {before['igor_x']} {before['igor_y']}"
        f" speed {before['igor_speed_x']} {before['igor_speed_y']}"
        f" facing {before['igor_direction']}"
        f" falling_from {'-' if before['igor_fall_start'] is None else before['igor_fall_start']}"
        f" shield {before['igor_shield']}"
        f" cycles {before['cycles_per_frame']}"
        f" friction {entrance.exit_from_the_previous_level['cycles_per_frame']}"
        f" dice {before['dice']}"
        f" letters {letters_to_draw(entrance)}"
        f" rolls {rolls}"
        f" shake {before['shake_left']} {before['shake_power']} {before['shake_total']}"
    )


def letters_to_draw(entrance: Entrance) -> int:
    """The letters of CRYSTAL that the level may give: more of them after many enemies died of the same bomb."""
    best_combo = entrance.just_before_the_level["best_combo"]
    return max(1, int(best_combo or 0))
