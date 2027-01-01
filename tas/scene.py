"""Tells what happens in the real game, one line per frame, for the tests of the fast game."""

from collections.abc import Sequence

from levels import Level, level_of
from real_game import Picture, Value

GAME = "#0::#0::GameManager::SELF::current"
IGOR = f"{GAME}::lists::4::0"
BOSS = f"{GAME}::lists::14::0"
MOST_ENEMIES = 32
MOST_BOMBS = 24
LETTERS = "CRISTAL"
"""Igor gains a life when he has them all, and the enemies of the level disappear."""


def _enemy(place: int) -> dict[str, str]:
    path = f"{GAME}::lists::16::{place}"
    return {
        f"enemy_{place}_number": f"{path}::uniqId",
        f"enemy_{place}_x": f"{path}::x",
        f"enemy_{place}_y": f"{path}::y",
        f"enemy_{place}_is_frozen": f"{path}::fl_freeze",
        f"enemy_{place}_is_knocked": f"{path}::fl_knock",
        f"enemy_{place}_is_dying": f"{path}::fl_kill",
    }


def _bomb(place: int) -> dict[str, str]:
    path = f"{GAME}::lists::8::{place}"
    return {
        f"bomb_{place}_x": f"{path}::x",
        f"bomb_{place}_y": f"{path}::y",
        f"bomb_{place}_is_exploding": f"{path}::fl_explode",
    }


WATCHED_TO_KNOW_THE_LEVEL = {
    "level": f"{GAME}::world::currentId",
    "dimension": f"{GAME}::currentDim",
    "level_behind_the_portal": f"{GAME}::nextLink::to_lid",
    "dimension_behind_the_portal": f"{GAME}::nextLink::to_did",
    "cycles_before_the_credits": f"{GAME}::endModeTimer",
}

WATCHED_BETWEEN_LEVELS = {
    **WATCHED_TO_KNOW_THE_LEVEL,
    "level_of_the_main_dimension": f"{GAME}::dimensions::0::currentId",
    "is_locked": f"{GAME}::fl_lock",
    "igor_x": f"{IGOR}::x",
    "igor_y": f"{IGOR}::y",
    "igor_speed_x": f"{IGOR}::dx",
    "igor_speed_y": f"{IGOR}::dy",
    "igor_direction": f"{IGOR}::dir",
    "igor_fall_start": f"{IGOR}::fallStart",
    "igor_shield": f"{IGOR}::shieldTimer",
    "igor_is_knocked": f"{IGOR}::fl_knock",
    "igor_knock_left": f"{IGOR}::knockTimer",
    "lives": f"{IGOR}::lives",
    "is_bomb_key_locked": f"{IGOR}::ctrl::keyLocks::32",
    "is_down_key_locked": f"{IGOR}::ctrl::keyLocks::40",
    "cycles_per_frame": "#0::#0::Timer::tmod",
    "best_combo": f"{GAME}::statsMan::stats::0::current",
    "shake_left": f"{GAME}::shakeTimer",
    "shake_total": f"{GAME}::shakeTotal",
    "shake_power": f"{GAME}::shakePower",
    **{f"has_letter_{letter}": f"{IGOR}::extendList::{place}" for place, letter in enumerate(LETTERS)},
}
"""Enough to know how a level is left and how the next one is entered. Reading a value at every frame is slow."""

WATCHED = {
    **WATCHED_BETWEEN_LEVELS,
    "igor_is_dying": f"{IGOR}::fl_kill",
    "igor_is_shielded": f"{IGOR}::fl_shield",
    "boss_x": f"{BOSS}::x",
    "boss_y": f"{BOSS}::y",
    "boss_is_shielded": f"{BOSS}::fl_shield",
    "boss_is_untouchable": f"{BOSS}::fl_immune",
    "boss_is_dying": f"{BOSS}::fl_death",
    **{name: path for place in range(MOST_ENEMIES) for name, path in _enemy(place).items()},
    **{name: path for place in range(MOST_BOMBS) for name, path in _bomb(place).items()},
}


def describe(pictures: Sequence[Picture], *, keys: Sequence[str], level: Level) -> list[str]:
    """One line per frame, until Igor dies or leaves the level."""
    enemy_numbers: list[Value] = []
    lines = []
    lives = pictures[0]["lives"]
    for picture, held in zip(pictures, keys, strict=True):
        story = held or "-"
        numbers = [picture[f"enemy_{place}_number"] for place in range(MOST_ENEMIES)]
        enemy_numbers += [number for number in numbers if number and number not in enemy_numbers]
        if level_of(picture) != level:
            return [*lines, f"{story} left"]
        if picture["igor_is_dying"] or _has_lost_a_life(picture, lives):
            return [*lines, f"{story} died"]
        lives = picture["lives"]
        lines.append(
            " ".join(
                [
                    story,
                    *_describe_igor(picture),
                    *_describe_enemies(picture, enemy_numbers),
                    *_describe_boss(picture),
                    *_describe_bombs(picture),
                    *describe_the_letters(picture),
                ]
            )
        )
    return lines


def _has_lost_a_life(picture: Picture, lives: Value) -> bool:
    """His points can also give him one."""
    return (picture["lives"] or 0) < (lives or 0)


def _describe_igor(picture: Picture) -> list[str]:
    return ["dice", str(picture["dice"]), "igor", _coordinate(picture["igor_x"]), _coordinate(picture["igor_y"])]


def _describe_enemies(picture: Picture, numbers: Sequence[object]) -> list[str]:
    places = {picture[f"enemy_{place}_number"]: place for place in range(MOST_ENEMIES)}
    words = []
    for number in numbers:
        if number not in places:
            words += ["enemy", "gone"]
            continue
        name = f"enemy_{places[number]}"
        words += ["enemy", _coordinate(picture[f"{name}_x"]), _coordinate(picture[f"{name}_y"]), _state(picture, name)]
    return words


def _state(picture: Picture, enemy: str) -> str:
    for state in ("dying", "frozen", "knocked"):
        if picture[f"{enemy}_is_{state}"]:
            return state
    return "healthy"


def _describe_boss(picture: Picture) -> list[str]:
    if picture["boss_x"] is None:
        return []
    states = [state for state in ("dying", "untouchable", "shielded") if picture[f"boss_is_{state}"]]
    return ["boss", _coordinate(picture["boss_x"]), _coordinate(picture["boss_y"]), *(states or ["bare"])[:1]]


def _describe_bombs(picture: Picture) -> list[str]:
    words = []
    for bomb in (f"bomb_{place}" for place in range(MOST_BOMBS)):
        if picture[f"{bomb}_x"] is not None:
            state = "exploding" if picture[f"{bomb}_is_exploding"] else "burning"
            words += ["bomb", _coordinate(picture[f"{bomb}_x"]), _coordinate(picture[f"{bomb}_y"]), state]
    return words


def describe_the_letters(picture: Picture) -> list[str]:
    collected = "".join(letter for letter in LETTERS if picture.get(f"has_letter_{letter}"))
    return ["collected", collected] if collected else []


def _coordinate(value: object) -> str:
    if not isinstance(value, float):
        raise TypeError(f"not a coordinate: {value}")
    return repr(round(value, 9))
