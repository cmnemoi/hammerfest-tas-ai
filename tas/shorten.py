"""Makes a recorded run shorter, without searching its levels again.

An order that the fast game does not know is played by the real game only, which removes some of its last keys.

The fast game looks for shortcuts: quicker ways through a level that change neither the luck nor the place of Igor
afterwards, so that the keys of the next levels still work. The real game then plays the whole run from the menu. The
route is written, with its libTAS movie and its text, only if it reaches its goal sooner.

Several machines can share the work: each one writes the shortcuts of its own seed in a file, and the real game does not
play. One machine then puts all the files together, and the real game plays once.

Usage: shorten.py RUN [--passes 2] [--searches 4] [--changes 10000] [--seed 0] [--shortcuts FILE...] [--only-write FILE]
"""

import argparse
import subprocess
from collections.abc import Callable, Sequence
from dataclasses import dataclass, replace
from functools import partial
from itertools import pairwise
from pathlib import Path
from tempfile import TemporaryDirectory
from time import monotonic

from chain import read_routes
from contree import ContreeMissed
from convert_inputs import inputs_of, stories_of
from cuts import quickest_end
from entrance import Entrance, NeverEntered, find_entrance
from game_files import prepare
from inputs import describe_inputs
from levels import Level
from libtas_movie import movie_of, write_movie
from order import OrderMissed
from play import RUNS, KeptRun
from real_game import Hold, Picture, RealGame
from run import BrokenRun, LevelRoute, Run, keys_of, read_run, write_run
from story import WATCHED_FOR_THE_STORY

ROOT = Path(__file__).resolve().parents[1]
FIND_SHORTCUTS = ROOT / "fast-game/target/release/find_shortcuts"
KEYS_OF_THE_FAST_GAME = set("LRUDS")


class NothingToShorten(Exception):
    pass


class NotQuicker(Exception):
    pass


REFUSALS = (BrokenRun, NeverEntered, OrderMissed, ContreeMissed, NotQuicker)


@dataclass(frozen=True)
class Shortcut:
    place: int
    """Of its level in the run, from 0."""
    holds: tuple[Hold, ...]


@dataclass(frozen=True)
class Effort:
    passes: int
    """Each one starts from the run that the one before has shortened."""
    searches: int
    """In each level."""
    changes_in_a_search: int
    seed: int


ONLY_PUT_TOGETHER = Effort(passes=0, searches=1, changes_in_a_search=1, seed=0)

type Choice = Callable[[Sequence[Shortcut]], Sequence[Shortcut]]
"""The shortcuts to take, without those that the real game refuses."""


@dataclass(frozen=True)
class ConfirmedRun:
    """The real game has played it, and it reaches its goal."""

    run: Run
    frames_until_the_goal: int
    text: str


def find_shortcuts(kept: KeptRun, run: Run, effort: Effort, *, known: Sequence[Path] = ()) -> list[Shortcut]:
    described = described_to_the_fast_game(run, kept.level_file)
    if not described.strip():
        raise NothingToShorten("the fast game can play no level of this run")
    command = command_of_the_search(effort, known=known, ends_with_a_crystal=kept.ends_with_a_crystal)
    return read_shortcuts(
        subprocess.run(command, input=described, stdout=subprocess.PIPE, text=True, check=True).stdout
    )


def command_of_the_search(effort: Effort, *, known: Sequence[Path], ends_with_a_crystal: bool) -> list[str]:
    numbers = (effort.passes, effort.searches, effort.changes_in_a_search, effort.seed)
    goal = "crystal" if ends_with_a_crystal else "exit"
    return [str(FIND_SHORTCUTS), *map(str, numbers), goal, *map(str, known)]


def quickest_without(
    kept: KeptRun, run: Run, candidates: Sequence[Shortcut], refused: Sequence[Shortcut]
) -> list[Shortcut]:
    """Those that can all be taken in the same run."""
    left = [shortcut for shortcut in candidates if shortcut not in refused]
    with TemporaryDirectory() as folder:
        file = Path(folder) / "shortcuts.txt"
        file.write_text(written_shortcuts(left))
        return find_shortcuts(kept, run, ONLY_PUT_TOGETHER, known=[file])


def described_to_the_fast_game(run: Run, level_file: Callable[[Level], Path | None]) -> str:
    """Three lines per level: its file, its entrance and its keys. They are empty if the fast game cannot play it."""
    lines: list[str] = []
    for route in run.levels:
        file = level_file(route.level)
        if file is None or not _can_be_played_by_the_fast_game(route):
            lines += ["", "", ""]
        else:
            lines += [str(file), route.entrance, _written(route.holds)]
    return "".join(f"{line}\n" for line in lines)


def _written(holds: Sequence[Hold]) -> str:
    return " ".join(f"{hold.keys or '-'}*{hold.frames}" for hold in holds)


def _can_be_played_by_the_fast_game(route: LevelRoute) -> bool:
    return bool(route.entrance) and all(
        set(hold.keys) <= KEYS_OF_THE_FAST_GAME and hold.milliseconds is None for hold in route.holds
    )


def read_shortcuts(text: str) -> list[Shortcut]:
    places = [int(line.split()[0]) for line in text.splitlines()]
    return [Shortcut(place, tuple(route)) for place, route in zip(places, read_routes(text), strict=True)]


def written_shortcuts(shortcuts: Sequence[Shortcut]) -> str:
    """Like the answer of the fast game."""
    return "".join(
        f"{shortcut.place} {sum(hold.frames for hold in shortcut.holds)} {_written(shortcut.holds)}\n"
        for shortcut in shortcuts
    )


def with_shortcuts(run: Run, shortcuts: Sequence[Shortcut]) -> Run:
    levels = list(run.levels)
    for shortcut in shortcuts:
        levels[shortcut.place] = replace(levels[shortcut.place], holds=shortcut.holds)
    return replace(run, levels=tuple(levels))


def keep_what_works(
    run: Run,
    shortcuts: Sequence[Shortcut],
    confirm: Callable[[Run], ConfirmedRun],
    *,
    choose_without: Choice | None = None,
) -> ConfirmedRun | None:
    """All the shortcuts at once if possible. Otherwise it gives up as few of them as it can.

    Playing a long run is slow. When the real game tells where the run breaks, the last shortcut before that place is the
    bad one. Another one of the same level may replace it. When it does not tell, each half is tried on its own, until
    the bad ones are alone.
    """
    refused: list[Shortcut] = []
    while shortcuts:
        try:
            return confirm(with_shortcuts(run, shortcuts))
        except BrokenRun as refusal:
            _tell_refusal(refusal, shortcuts)
            before = [shortcut for shortcut in shortcuts if shortcut.place <= refusal.place]
            if not before:
                raise
            refused.append(max(before, key=lambda shortcut: shortcut.place))
            chosen = choose_without(refused) if choose_without else shortcuts
            shortcuts = [shortcut for shortcut in chosen if shortcut not in refused]
        except REFUSALS as refusal:
            _tell_refusal(refusal, shortcuts)
            return _keep_what_works_in_each_half(run, shortcuts, confirm)
    return None


def _keep_what_works_in_each_half(
    run: Run, shortcuts: Sequence[Shortcut], confirm: Callable[[Run], ConfirmedRun]
) -> ConfirmedRun | None:
    if len(shortcuts) == 1:
        return None
    half = len(shortcuts) // 2
    first = keep_what_works(run, shortcuts[:half], confirm)
    both = keep_what_works(first.run if first else run, shortcuts[half:], confirm)
    return both or first


def _tell_refusal(refusal: Exception, shortcuts: Sequence[Shortcut]) -> None:
    print(f"refused by the real game with {len(shortcuts)} shortcuts: {refusal}", flush=True)


def frames_to_beat(kept: KeptRun, run: Run) -> int:
    """The keys alone do not tell when Igor takes a crystal. The levels of a long run do, and playing it is slow."""
    return kept.frames_until_the_goal(run, kept.play(run) if kept.ends_with_a_crystal else [])


def confirm_with_the_real_game(kept: KeptRun, run: Run, frames_to_beat: int) -> ConfirmedRun:
    pictures = kept.play(run, also_watched=WATCHED_FOR_THE_STORY)
    run = with_its_entrances(run, pictures[1:], lambda entrance: kept.describe_entrance(entrance, run.options))
    text = describe_inputs(run, stories_of(run, kept, pictures))
    frames = kept.frames_until_the_goal(run, pictures)
    if frames >= frames_to_beat:
        raise NotQuicker(f"it reaches its goal after {frames} frames, and the current one after {frames_to_beat}")
    return ConfirmedRun(run, frames, text)


def with_its_entrances(run: Run, pictures: Sequence[Picture], describe_entrance: Callable[[Entrance], str]) -> Run:
    """A shortcut may change the entrance of the levels that come before the one where nothing changes any more."""
    levels = [run.levels[0]]
    start = 0
    for place, (route, following) in enumerate(pairwise(run.levels)):
        frames = route.frames + route.wait
        entrance = find_entrance(pictures[start : start + frames + 1], level=following.level)
        if entrance.frames_before_the_level != frames:
            raise BrokenRun(
                f"level {following.level} starts after {entrance.frames_before_the_level} frames, not {frames}",
                place=place,
            )
        levels.append(replace(following, entrance=describe_entrance(entrance)))
        start += frames
    return replace(run, levels=tuple(levels))


def find_a_quicker_end(kept: KeptRun, run: Run) -> list[Shortcut]:
    """In the real game."""
    *before, last = run.levels
    way = keys_of(before)
    with RealGame(
        prepare(run.options, kept.contree),
        watched=kept.watched,
        time_of_the_first_roll=run.time_of_the_first_roll,
    ) as game:
        start = game.play(game.beginning, way)
        end = quickest_end(
            game,
            start.end,
            last.holds,
            lambda pictures: kept.frames_until_the_goal(run, [*start.pictures, *pictures]),
            REFUSALS,
        )
    return [Shortcut(len(before), end)] if end else []


def write_shortcuts(kept: KeptRun, effort: Effort, file: Path, *, known: Sequence[Path] = ()) -> None:
    run = read_run(kept.route)
    started = monotonic()
    shortcuts = find_shortcuts(kept, run, effort, known=known)
    _tell_shortcuts(run, shortcuts, seconds=monotonic() - started)
    file.write_text(written_shortcuts(shortcuts))


def shorten(kept: KeptRun, effort: Effort, *, known: Sequence[Path] = ()) -> None:
    started = monotonic()
    run = read_run(kept.route)
    choose_without: Choice | None = None
    try:
        shortcuts = find_shortcuts(kept, run, effort, known=known)
    except NothingToShorten:
        if not kept.ends_with_a_crystal:
            raise
        shortcuts = find_a_quicker_end(kept, run)
    else:
        candidates = [*shortcuts, *(shortcut for file in known for shortcut in read_shortcuts(file.read_text()))]
        choose_without = partial(quickest_without, kept, run, candidates)

    _tell_shortcuts(run, shortcuts, seconds=monotonic() - started)
    current_frames = frames_to_beat(kept, run)
    confirmed = keep_what_works(
        run,
        shortcuts,
        lambda shorter: confirm_with_the_real_game(kept, shorter, current_frames),
        choose_without=choose_without,
    )
    if confirmed is None:
        print(f"{kept.route.name} stays as it was")
        return
    write_run(confirmed.run, kept.route)
    write_movie(confirmed.run, movie_of(kept.route))
    inputs_of(kept.route).write_text(confirmed.text)
    print(
        f"{kept.route.name} is written: {confirmed.frames_until_the_goal} frames until its goal instead of {current_frames}"
    )


def _tell_shortcuts(run: Run, shortcuts: Sequence[Shortcut], *, seconds: float) -> None:
    for shortcut in shortcuts:
        current, frames = run.levels[shortcut.place], sum(hold.frames for hold in shortcut.holds)
        print(f"level {current.level}: {frames} frames instead of {current.frames}", flush=True)
    print(f"{len(shortcuts)} shortcuts found in {seconds:.0f} seconds", flush=True)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("run", choices=RUNS)
    parser.add_argument(
        "--passes", type=int, default=2, help="how many times the fast game starts again from the shorter run"
    )
    parser.add_argument("--searches", type=int, default=4, help="in each level, for each pass")
    parser.add_argument("--changes", type=int, default=10_000, help="how many changes of the keys a search tries")
    parser.add_argument("--seed", type=int, default=0, help="another one finds other shortcuts")
    parser.add_argument(
        "--shortcuts", type=Path, nargs="+", default=[], help="files of other machines: the search starts from them"
    )
    parser.add_argument(
        "--only-write", type=Path, help="write the shortcuts in this file, without playing them in the real game"
    )
    arguments = parser.parse_args()
    effort = Effort(arguments.passes, arguments.searches, arguments.changes, arguments.seed)
    try:
        if arguments.only_write:
            write_shortcuts(RUNS[arguments.run], effort, arguments.only_write, known=arguments.shortcuts)
        else:
            shorten(RUNS[arguments.run], effort, known=arguments.shortcuts)
    except NothingToShorten as reason:
        raise SystemExit(f"{arguments.run} stays as it was: {reason}")


if __name__ == "__main__":
    main()
