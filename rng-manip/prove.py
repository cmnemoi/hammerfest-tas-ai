"""Proves that the tool works: a robot plays the real game, tells the tool only what the screen shows, and follows its advice.

python rng-manip/prove.py GAME... (needs setup, a few minutes per game)

A GAME is any number: it chooses the seed of the dice.

The robot kills the enemy of level 2 with real bombs. In the next levels it throws them out of the level at once.
"""

import json
import random
import subprocess
import sys
from collections import Counter
from collections.abc import Iterator
from contextlib import contextmanager
from dataclasses import dataclass, field
from itertools import pairwise
from pathlib import Path
from typing import ClassVar

import game_files
from real_game import Continuation, Hold, Moment, Picture, Played, RealGame
from record_levels import (
    FIRST_ID_OF_POINTS,
    FRAMES_BEFORE_THE_GAME,
    FRAMES_BETWEEN_LETTERS,
    FRAMES_TO_LAND,
    GAME,
    LETTER,
    STEPS_ON_THE_SPOT,
    TILE,
    WATCHED,
    letters_shown,
    objects_shown,
)
from write_catalogue import COLUMNS, LETTERS

ADVISER = ["node", str(Path(__file__).resolve().parent / "advise.js")]
IGOR = f"{GAME}::lists::4::0"
ENEMY = f"{GAME}::lists::16::0"
BOMBS_AT_ONCE = 4
WATCHED_BY_THE_ROBOT = WATCHED | {
    "level": f"{GAME}::world::currentId",
    "igor_is_dying": f"{IGOR}::fl_kill",
    "enemies": f"{GAME}::lists::16::length",
    **{f"bomb{index}": f"{GAME}::lists::5::{index}::uniqId" for index in range(BOMBS_AT_ONCE)},
    "igor_x": f"{IGOR}::x",
    "enemy_is_frozen": f"{ENEMY}::fl_freeze",
    "enemy_is_on_the_ground": f"{ENEMY}::fl_stable",
}

SEED = 20270101
FIRST_LEVEL = 2
TIME_OF_A_GAME = 1791142419001000
LETTERS_TO_SEARCH = 4
"""The fireball comes before the sixth: Igor has 6 lives."""
OUT_OF_THE_LEVEL = (200, 530)
EXIT = (200, 530)
LETTERS_TO_PASS_THE_STARS = 2
ATTEMPTS_AT_ONCE = 24
FRAMES_TO_KILL = 220
FRAMES_TO_DIE = 30
FRAMES_BEFORE_THE_FIREBALL = 52 * 40
FRAMES_PER_BOMB = 34
LEVEL_WITH_A_RAY = 6
FAR_FROM_THE_RAY = (330, 395)
"""Igor throws blue bombs once he has gone through the ray, and a blue bomb never rolls the dice."""
FARTHEST_STEP = 40
LAST_LETTER_BEFORE_THE_FIREBALL = 4
LAST_LEVEL = 6
FRAMES_TO_LEAVE = 200
FRAMES_OF_A_BOMB = 80
ONE_MORE_BOMB = [Hold("S", 2), Hold("", 6)]
WAIT_FOR_A_BOMB = STEPS_ON_THE_SPOT * 4


type Keys = list[Hold]


class IgorDidNotLeave(Exception):
    """Something killed him on his way out."""


@dataclass
class Adviser:
    """The tool, in the hands of the robot."""

    process: subprocess.Popen
    answer: dict = field(default_factory=dict)

    def tell(self, kind: str, **facts: object) -> dict:
        self.process.stdin.write(json.dumps({"type": kind, **facts}) + "\n")
        self.process.stdin.flush()
        self.answer = json.loads(self.process.stdout.readline())
        return self.answer


@contextmanager
def an_adviser() -> Iterator[Adviser]:
    with subprocess.Popen(ADVISER, stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True) as process:
        yield Adviser(process)
        process.stdin.close()


class Robot:
    _keys_that_killed: ClassVar[list[Keys]] = []
    """The enemy of level 2 moves the same way in many games: what killed it once works again."""

    def __init__(self, game: RealGame, adviser: Adviser, start: Moment, chance: random.Random) -> None:
        self._game = game
        self._adviser = adviser
        self._now = start
        self._chance = chance
        self._pictures_here: list[Picture] = []
        self._arrive()

    def find_the_dice(self) -> None:
        """Waits for the letters of level 2 without any bomb."""
        self._watch_letters(LETTERS_TO_SEARCH)
        found = self._adviser.tell("search")
        print(f"  {len(found['candidates'])} state(s) fit {len(found['falls'])} letters and 2 objects")

    def follow_the_advice(self) -> int | None:
        """Goes from level to level until the tool promises an object, and says which one the real game shows."""
        while self._now.picture["level"] <= LAST_LEVEL:
            self._wait_as_told(self._best_route())
            self._kill_everyone()
            route = self._best_route()
            print(f"  {_in_words(route)}" if route else "  no calm route from here")
            is_done = self._explode(route["stages"][0]["bombs"] if route else 0)
            self._leave()
            if route and len(route["stages"]) == 1 and is_done:
                return self._object_shown()
        return None

    def _wait_as_told(self, route: dict | None) -> None:
        """Without any route, the letters after the stars are the best way to get one."""
        if route and route["stages"][0]["pace"] != "stars":
            return
        self._watch_letters(max(0, LETTERS_TO_PASS_THE_STARS - self._letters_seen))
        while len(self._adviser.answer["candidates"]) > 1 and self._can_wait_for_a_letter():
            self._watch_letters(1)

    def _best_route(self) -> dict | None:
        """The robot does not know how to dodge the fireball."""
        return next(
            (route for route in self._adviser.answer["routes"] if route["isCalm"] or self._is_nearly_done(route)), None
        )

    def _is_nearly_done(self, route: dict) -> bool:
        """The tool guesses the time. The robot has a clock."""
        return len(route["stages"]) == 1 and self._has_time_for(route["stages"][0]["bombs"])

    def _has_time_for(self, bombs: int) -> bool:
        frames_left = self._arrival + FRAMES_BEFORE_THE_FIREBALL - self._now.picture["frame"]
        return bombs * FRAMES_PER_BOMB < frames_left

    def _can_wait_for_a_letter(self) -> bool:
        """The letters before the stars say nothing: nobody knows yet where the stars will lead."""
        letters = self._letters_seen
        return LETTERS_TO_PASS_THE_STARS <= letters < LAST_LETTER_BEFORE_THE_FIREBALL

    def _watch_letters(self, count: int) -> None:
        """Tells where each letter lands. Nobody sees a letter that falls on Igor: he takes it at once."""
        cells = []
        for _ in range(count):
            self._letters_seen += 1
            landed = self._arrival + self._letters_seen * FRAMES_BETWEEN_LETTERS + FRAMES_TO_LAND
            while (left := int(landed - self._now.picture["frame"]) // 2) > 0:
                self._stay_away_from_the_ray()
                self._play(STEPS_ON_THE_SPOT * min(left, FARTHEST_STEP))
            letters = letters_shown(self._now.picture)
            cells.append(_cell_of(letters[0]) if letters else None)
        self._tell_the_objects()
        for cell in cells:
            self._adviser.tell("fall", cell=cell)

    def _arrive(self) -> None:
        """The dice roll when the level begins."""
        before = self._now.picture["dice"]
        self._letters_seen = 0
        while self._now.picture["dice"] == before:
            self._play(STEPS_ON_THE_SPOT)
        self._arrival = self._now.picture["frame"]
        self._pictures_here = []

    def _stay_away_from_the_ray(self) -> None:
        place, _ = FAR_FROM_THE_RAY
        igor = self._now.picture
        if igor["level"] == LEVEL_WITH_A_RAY and abs(igor["igor_x"] - place) > FARTHEST_STEP:
            self._now = self._game.call(self._now, f"{IGOR}::moveTo", *FAR_FROM_THE_RAY)

    def _tell_the_objects(self) -> None:
        """A clue stays unknown when Igor took the object as soon as it appeared."""
        letter = effect = points = None
        for picture in self._pictures_here:
            special = objects_shown(picture, "special")
            for seen in special:
                if seen["id"] == LETTER:
                    letter = list(LETTERS)[int(seen["subId"])]
                else:
                    effect = int(seen["id"])
            for seen in objects_shown(picture, "object"):
                if seen not in special:
                    points = FIRST_ID_OF_POINTS + int(seen["id"])
        self._adviser.tell("sighting", sighting={"letter": letter, "effect": effect, "points": points})

    def _kill_everyone(self) -> None:
        if self._now.picture["level"] == FIRST_LEVEL:
            self._kill_with_bombs()
        while self._now.picture["enemies"]:
            self._now = self._game.call(self._now, f"{ENEMY}::moveTo", *OUT_OF_THE_LEVEL)
            self._play(STEPS_ON_THE_SPOT * FRAMES_TO_DIE)
            self._adviser.tell("death")

    def _kill_with_bombs(self) -> None:
        """Tries the keys of the other games, then random ones, and counts what a player would count."""
        attempts = list(self._keys_that_killed)
        while not any(map(self._kills, attempts)):
            attempts = self._new_keys_that_kill()

    def _kills(self, keys: Keys) -> bool:
        played = self._game.play(self._now, keys)
        if not self._is_a_clean_kill(played):
            self._game.forget(played.end)
            return False
        if keys not in self._keys_that_killed:
            self._keys_that_killed.append(keys)
        self._tell_what_happened([self._now.picture, *played.pictures])
        self._now = played.end
        return True

    def _new_keys_that_kill(self) -> list[Keys]:
        attempts = [list(self._random_keys()) for _ in range(ATTEMPTS_AT_ONCE)]
        results = self._game.play_all([Continuation(self._now, keys) for keys in attempts])
        for played in results:
            self._game.forget(played.end)
        return [keys for keys, played in zip(attempts, results, strict=True) if self._is_a_clean_kill(played)]

    def _is_a_clean_kill(self, played: Played) -> bool:
        end = played.end.picture
        is_alive = end["lives"] == self._now.picture["lives"] and not end["igor_is_dying"]
        is_over = end["enemies"] == 0 and not _bombs_shown(end)
        is_still_here = end["level"] == self._now.picture["level"]
        return is_alive and is_over and is_still_here and not _a_letter_falls(played.pictures)

    def _tell_what_happened(self, pictures: list[Picture]) -> None:
        events = _count_what_happens(pictures)
        print(f"  the enemy is dead: {dict(events)}")
        for kind in events.elements():
            self._adviser.tell(kind)

    def _random_keys(self) -> Iterator[Hold]:
        frames = 0
        while frames < FRAMES_TO_KILL:
            hold = Hold(
                self._chance.choice(["L", "R", "LU", "RU", "LS", "RS", "S", "D"]),
                self._chance.choice([2, 5, 9, 17, 30]),
            )
            frames += hold.frames
            yield hold
        yield from STEPS_ON_THE_SPOT * (FRAMES_OF_A_BOMB // 2)

    def _explode(self, count: int) -> bool:
        """Tells if there was time for all of them. A player who runs out of time leaves, and asks for another route."""
        if not self._has_time_for(count):
            return False
        exploded = 0
        while exploded < count:
            self._stay_away_from_the_ray()
            left = count - exploded - len(_bombs_shown(self._now.picture))
            before = self._now.picture
            pictures = self._play(ONE_MORE_BOMB if left > 0 else WAIT_FOR_A_BOMB)
            exploded += _count_what_happens([before, *pictures])["bomb"]
        for _ in range(exploded):
            self._adviser.tell("bomb")
        return True

    def _leave(self) -> None:
        self._now = self._game.call(self._now, f"{IGOR}::moveTo", *EXIT)
        level, left_at = self._now.picture["level"], self._now.picture["frame"]
        while self._now.picture["level"] == level:
            self._play(STEPS_ON_THE_SPOT)
            if self._now.picture["frame"] > left_at + FRAMES_TO_LEAVE:
                raise IgorDidNotLeave
        self._arrive()
        self._adviser.tell("departure")

    def _object_shown(self) -> int:
        while True:
            self._play(STEPS_ON_THE_SPOT * (FRAMES_TO_DIE // 2))
            for seen in objects_shown(self._now.picture, "special"):
                if seen["id"] != LETTER:
                    return int(seen["id"])

    def _play(self, holds: list[Hold]) -> list[Picture]:
        previous = self._now
        played = self._game.play(previous, holds)
        self._now = played.end
        self._game.forget(previous)
        self._pictures_here += played.pictures
        return played.pictures


def _cell_of(letter: Picture) -> int:
    row = int(letter["y"] // TILE) - 1
    return row * COLUMNS + int(letter["x"] // TILE)


def _bombs_shown(picture: Picture) -> set[float]:
    return {picture[f"bomb{index}"] for index in range(BOMBS_AT_ONCE)} - {None}


def _a_letter_falls(pictures: list[Picture]) -> bool:
    return any(letters_shown(after) and not letters_shown(before) for before, after in pairwise(pictures))


def _count_what_happens(pictures: list[Picture]) -> Counter:
    events: Counter = Counter()
    for before, after in pairwise(pictures):
        events["bomb"] += len(_bombs_shown(before) - _bombs_shown(after))
        events["death"] += max(0, int(before["enemies"] - after["enemies"]))
        lands = after["enemy_is_frozen"] and after["enemy_is_on_the_ground"] and not before["enemy_is_on_the_ground"]
        events["landing"] += bool(lands)
    return events


def _in_words(route: dict) -> str:
    stages = ", ".join(f"level {stage['level']} {stage['pace']} {stage['bombs']} bombs" for stage in route["stages"])
    return f"{stages}, for {route['object']['name']}"


def prove(number: int) -> bool | None:
    """Tells if the object of the tool appears. Nothing when no calm route appears before level 7."""
    files = game_files.prepare([], in_low_detail=True)
    time = TIME_OF_A_GAME + 1_234_567 * number
    with RealGame(files, watched=WATCHED_BY_THE_ROBOT, time_of_the_first_roll=time) as game, an_adviser() as adviser:
        beginning = game.play(game.beginning, [Hold("", FRAMES_BEFORE_THE_GAME)]).end
        arrival = game.call(beginning, f"{GAME}::goto", FIRST_LEVEL)
        robot = Robot(game, adviser, arrival, random.Random(SEED + number))
        robot.find_the_dice()
        shown = robot.follow_the_advice()
        if shown is None:
            return None
        expected = adviser.answer["expected"]
        print(f"  the tool says {expected['effect']}, the game shows {shown}")
        return shown == expected["effect"]


if __name__ == "__main__":
    for number in map(int, sys.argv[1:]):
        print(f"game {number}", flush=True)
        prove(number)
