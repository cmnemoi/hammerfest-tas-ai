"""Writes the keys of a run as a text for people, or reads that text back.

The real game plays the run in both directions: it tells what happens beside the keys, and it refuses a text that
does not reach the goal of the run. The route then stays as it was.

Usage: convert_inputs.py write RUN...
       convert_inputs.py apply RUN...
"""

import argparse
from collections.abc import Callable, Mapping, Sequence
from dataclasses import replace
from itertools import pairwise
from pathlib import Path

from chain import PlaysFromTheBeginning, longest_transition_after
from entrance import Entrance, NeverEntered, find_entrance
from game_files import prepare
from inputs import Story, UnreadableInputs, describe_inputs, joined, read_inputs
from levels import LAST_LEVEL, Itinerary, Level, enemies_of, itinerary_of
from order import OrderMissed
from play import RUNS, KeptRun
from real_game import Hold, Moment, Picture, RealGame
from run import BrokenRun, LevelRoute, Run, keys_of, read_run, write_run
from scene import WATCHED_BETWEEN_LEVELS
from story import WATCHED_FOR_THE_STORY, tell_story


def inputs_of(route: Path) -> Path:
    return route.with_suffix(".txt")


def write_inputs(kept: KeptRun, photographs: Mapping[int, Path] = {}) -> Path:
    """The real game plays the run once. It refuses a run that misses its goal, and takes photographs on its way."""
    run, text = read_run(kept.route), inputs_of(kept.route)
    text.write_text(told_by_the_real_game(run, kept, photographs))
    return text


def told_by_the_real_game(run: Run, kept: KeptRun, photographs: Mapping[int, Path] = {}) -> str:
    pictures = kept.play(run, also_watched=WATCHED_FOR_THE_STORY, photographs=photographs)
    return describe_inputs(run, stories_of(run, kept, pictures))


def stories_of(run: Run, kept: KeptRun, pictures: Sequence[Picture]) -> list[Story]:
    """What the pictures show in each level, until the first frame of the next one."""
    before, *pictures = pictures
    stories: list[Story] = []
    for route in run.levels:
        frames = route.frames + route.wait
        in_the_level, pictures = pictures[:frames], pictures[frames:]
        file = kept.level_file(route.level)
        stories.append(tell_story(before, in_the_level, keys_of([route]), enemies_of(file) if file else {}))
        before = in_the_level[-1]
    return stories


def apply_inputs(kept: KeptRun) -> bool:
    """False if the text asks for the same keys as the route."""
    asked = read_inputs(inputs_of(kept.route).read_text())
    if has_the_same_keys(asked, read_run(kept.route)):
        return False
    with RealGame(
        prepare(asked.options, kept.contree),
        watched=WATCHED_BETWEEN_LEVELS,
        time_of_the_first_roll=asked.time_of_the_first_roll,
    ) as game:
        run = measured(asked, game, lambda entrance: kept.describe_entrance(entrance, asked.options))
    text = told_by_the_real_game(run, kept)
    write_run(run, kept.route)
    inputs_of(kept.route).write_text(text)
    return True


def has_the_same_keys(one: Run, other: Run) -> bool:
    return _without_what_the_game_tells(one) == _without_what_the_game_tells(other)


def _without_what_the_game_tells(run: Run) -> Run:
    return replace(
        run, levels=tuple(replace(route, entrance="", holds=tuple(joined(route.holds))) for route in run.levels)
    )


def measured(run: Run, game: PlaysFromTheBeginning, describe_entrance: Callable[[Entrance], str]) -> Run:
    """With the entrance of each level, and the real time to go from one to the next."""
    itinerary = itinerary_of(run.options)
    moment, entrance = game.beginning, run.levels[0].entrance
    levels: list[LevelRoute] = []
    for route, following in pairwise(run.levels):
        wait, arrival = _transition_after(route, following.level, itinerary, game, moment)
        levels.append(replace(route, entrance=entrance, wait=wait))
        moment = game.play(moment, keys_of(levels[-1:])).end
        entrance = describe_entrance(arrival)
    last = replace(run.levels[-1], entrance=entrance)
    return replace(run, levels=(*levels, _with_its_real_wait(last, itinerary, game, moment)))


def _with_its_real_wait(
    last: LevelRoute, itinerary: Itinerary, game: PlaysFromTheBeginning, start: Moment
) -> LevelRoute:
    """An order, or the last level of the game, leads to no other level: its wait only shows how it ends."""
    if last.level == LAST_LEVEL or last.level not in itinerary.levels:
        return last
    try:
        wait, _ = _transition_after(last, itinerary.after(last.level), itinerary, game, start)
    except NeverEntered:
        return last
    return replace(last, wait=wait)


def _transition_after(
    route: LevelRoute, next_level: Level, itinerary: Itinerary, game: PlaysFromTheBeginning, start: Moment
) -> tuple[int, Entrance]:
    pictures = game.play(start, [*route.holds, Hold("", longest_transition_after(route.level, itinerary))]).pictures
    arrival = find_entrance(pictures, level=next_level)
    wait = arrival.frames_before_the_level - route.frames
    if wait <= 0:
        raise NeverEntered(f"Igor leaves level {route.level} long before its last key")
    return wait, arrival


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("direction", choices=["write", "apply"])
    parser.add_argument("runs", nargs="+", choices=RUNS)
    arguments = parser.parse_args()
    for name in arguments.runs:
        kept = RUNS[name]
        if arguments.direction == "write":
            print(write_inputs(kept))
            continue
        try:
            has_changed = apply_inputs(kept)
        except (UnreadableInputs, NeverEntered, OrderMissed, BrokenRun) as refusal:
            raise SystemExit(f"{inputs_of(kept.route).name} is refused, {kept.route.name} stays as it was: {refusal}")
        print(f"{kept.route.name} is written: mise run film {name}" if has_changed else f"{name}: the same keys")


if __name__ == "__main__":
    main()
