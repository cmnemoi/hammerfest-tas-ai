"""Tells what happens in the real game, one line per frame, for the tests of the fast game."""

from collections.abc import Sequence

from real_game import Picture

GAME = "#0::#0::GameManager::SELF::current"
IGOR = f"{GAME}::lists::4::0"
MOST_ENEMIES = 8
MOST_BOMBS = 3
LIVES_AT_THE_START = 6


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
    path = f"{GAME}::lists::5::{place}"
    return {
        f"bomb_{place}_x": f"{path}::x",
        f"bomb_{place}_y": f"{path}::y",
        f"bomb_{place}_is_exploding": f"{path}::fl_explode",
    }


WATCHED_BETWEEN_LEVELS = {
    "level": f"{GAME}::world::currentId",
    "igor_x": f"{IGOR}::x",
    "igor_y": f"{IGOR}::y",
    "igor_speed_x": f"{IGOR}::dx",
    "igor_speed_y": f"{IGOR}::dy",
    "igor_direction": f"{IGOR}::dir",
    "igor_fall_start": f"{IGOR}::fallStart",
    "igor_shield": f"{IGOR}::shieldTimer",
    "cycles_per_frame": "#0::#0::Timer::tmod",
    "enemies": f"{GAME}::lists::16::length",
    "best_combo": f"{GAME}::statsMan::stats::0::current",
    "shake_left": f"{GAME}::shakeTimer",
    "shake_total": f"{GAME}::shakeTotal",
    "shake_power": f"{GAME}::shakePower",
}
"""Enough to know how a level is left and how the next one is entered. Reading a value at every frame is slow."""

WATCHED = {
    **WATCHED_BETWEEN_LEVELS,
    "lives": f"{IGOR}::lives",
    "igor_is_dying": f"{IGOR}::fl_kill",
    "igor_is_shielded": f"{IGOR}::fl_shield",
    **{name: path for place in range(MOST_ENEMIES) for name, path in _enemy(place).items()},
    **{name: path for place in range(MOST_BOMBS) for name, path in _bomb(place).items()},
}


def describe(pictures: Sequence[Picture], *, keys: Sequence[str], level: int) -> list[str]:
    """One line per frame, until Igor dies or leaves the level."""
    enemy_numbers = [number for place in range(MOST_ENEMIES) if (number := pictures[0][f"enemy_{place}_number"])]
    lines = []
    for picture, held in zip(pictures, keys, strict=True):
        story = held or "-"
        if picture["level"] != level:
            return [*lines, f"{story} left"]
        if picture["igor_is_dying"] or picture["lives"] != LIVES_AT_THE_START:
            return [*lines, f"{story} died"]
        lines.append(
            " ".join(
                [story, *_describe_igor(picture), *_describe_enemies(picture, enemy_numbers), *_describe_bombs(picture)]
            )
        )
    return lines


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


def _describe_bombs(picture: Picture) -> list[str]:
    words = []
    for bomb in (f"bomb_{place}" for place in range(MOST_BOMBS)):
        if picture[f"{bomb}_x"] is not None:
            state = "exploding" if picture[f"{bomb}_is_exploding"] else "burning"
            words += ["bomb", _coordinate(picture[f"{bomb}_x"]), _coordinate(picture[f"{bomb}_y"]), state]
    return words


def _coordinate(value: object) -> str:
    if not isinstance(value, float):
        raise TypeError(f"not a coordinate: {value}")
    return repr(round(value, 9))
