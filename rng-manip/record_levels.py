"""Records the dice and the objects of the real game in the silent levels, for the tests of the tool.

python rng-manip/record_levels.py (needs setup)
"""

import json
from collections.abc import Sequence
from dataclasses import replace
from itertools import pairwise
from pathlib import Path

import game_files
from real_game import Hold, Picture, RealGame
from write_catalogue import FAMILIES_OF_A_NEW_ACCOUNT, SILENT_LEVELS

RECORDINGS = Path(__file__).resolve().parent / "tool/tests/recordings"

GAME = "#0::#0::GameManager::SELF::current"
OBJECTS_AT_ONCE = 3
LISTS = {"object": f"{GAME}::lists::2", "special": f"{GAME}::lists::3"}
"""The letters and the effect object are in both, the points object only in the first."""
WATCHED = {
    f"{kind}{index}_{part}": f"{path}::{index}::{part}"
    for kind, path in LISTS.items()
    for index in range(OBJECTS_AT_ONCE)
    for part in ("id", "subId", "x", "y")
} | {"lives": f"{GAME}::lists::4::0::lives"}

TILE = 20
LETTER = 0
FIRST_ID_OF_POINTS = 1000
"""The game takes it off the number of a points object once it is shown."""
FRAMES_BEFORE_THE_GAME = 60
FRAMES_BETWEEN_LETTERS = 400
FRAMES_TO_LAND = 60
SECONDS = 58
"""Before the fireball can kill Igor, which would roll the dice."""
TIMES_OF_THE_FIRST_ROLL = {level: 1791142419001000 + 777_777 * level for level in SILENT_LEVELS}
LEVEL_WITHOUT_QUESTS = 3
"""Recorded again for a player who did no quest, and draws other objects."""
WITHOUT_QUESTS = replace(
    game_files.HAMMERFEST_DELUXE,
    name="hammerfest-deluxe-without-quests",
    families=tuple(sorted(FAMILIES_OF_A_NEW_ACCOUNT)),
)
STEPS_ON_THE_SPOT = [Hold("L", 1), Hold("R", 1)]
"""Igor rolls the dice when he is bored."""


def record_level(level: int, contree: game_files.Contree = game_files.HAMMERFEST_DELUXE) -> dict:
    files = game_files.prepare([], contree, in_low_detail=True)
    with RealGame(files, watched=WATCHED, time_of_the_first_roll=TIMES_OF_THE_FIRST_ROLL[level]) as game:
        beginning = game.play(game.beginning, [Hold("", FRAMES_BEFORE_THE_GAME)]).end
        arrival = game.call(beginning, f"{GAME}::goto", level)
        pictures = game.play(arrival, STEPS_ON_THE_SPOT * (SECONDS * 20)).pictures
    return _describe(level, arrival.picture, pictures)


def _describe(level: int, arrival: Picture, pictures: Sequence[Picture]) -> dict:
    entry = next(picture for picture in pictures if picture["dice"] != arrival["dice"])
    falls = []
    for index, (before, after) in enumerate(pairwise(pictures)):
        if letters_shown(after) and not letters_shown(before):
            letter = letters_shown(pictures[index + FRAMES_TO_LAND])[0]
            falls.append(
                {
                    "letter": int(letter["subId"]),
                    "column": int(letter["x"] // TILE),
                    "row": int(letter["y"] // TILE) - 1,
                    "dice": after["dice"],
                }
            )
    return {
        "level": level,
        "dice_before": arrival["dice"],
        "dice_after_the_entry": entry["dice"],
        "effect": next(
            int(seen["id"])
            for picture in pictures
            for seen in objects_shown(picture, "special")
            if seen["id"] != LETTER
        ),
        "points": FIRST_ID_OF_POINTS
        + next(
            int(seen["id"])
            for picture in pictures
            for seen in objects_shown(picture, "object")
            if seen not in objects_shown(picture, "special")
        ),
        "falls": falls,
        "lives": [pictures[0]["lives"], pictures[-1]["lives"]],
    }


def _write(recording: dict, name: str) -> None:
    (RECORDINGS / f"{name}.json").write_text(json.dumps(recording, indent=1) + "\n")


def letters_shown(picture: Picture) -> list[Picture]:
    return [seen for seen in objects_shown(picture, "special") if seen["id"] == LETTER]


def objects_shown(picture: Picture, kind: str) -> list[Picture]:
    objects = [
        {part: picture[f"{kind}{index}_{part}"] for part in ("id", "subId", "x", "y")}
        for index in range(OBJECTS_AT_ONCE)
    ]
    return [seen for seen in objects if seen["id"] is not None]


if __name__ == "__main__":
    RECORDINGS.mkdir(parents=True, exist_ok=True)
    for level in SILENT_LEVELS:
        _write(record_level(level), f"level_{level}")
    _write(record_level(LEVEL_WITHOUT_QUESTS, WITHOUT_QUESTS), f"level_{LEVEL_WITHOUT_QUESTS}_without_quests")
