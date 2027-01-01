"""Look for short cuts in the recorded no-object run. Never overwrite the reference."""

import argparse
import subprocess
from concurrent.futures import ThreadPoolExecutor
from dataclasses import replace
from itertools import batched
from pathlib import Path
from time import monotonic

from chain import read_routes
from entrance import NeverEntered, describe_entrance, find_entrance
from game_files import prepare
from levels import LAST_LEVEL, level_file
from real_game import Hold, RealGame
from run import ROUTE, BrokenRun, check_run, keys_of, read_run, write_run
from scene import WATCHED_BETWEEN_LEVELS

ROOT = Path(__file__).resolve().parents[1]
CUTS = ROOT / "fast-game/target/release/cuts"
OUTPUT = ROOT / "build/shorter.json"
MAX_CUT = 12


def windows(keys, length):
    """Moving a deletion by one frame changes only the key at its left edge."""
    yield 0
    for start in range(1, len(keys) - length + 1):
        if keys[start - 1] != keys[start + length - 1]:
            yield start


def cuts(part):
    keys = [hold.keys for hold in part.holds for _ in range(hold.frames)]
    for length in range(1, min(MAX_CUT + 1, len(keys))):
        for start in windows(keys, length):
            yield start, length


def splice(original, trial, entrance):
    """Accept only a strict gain including transitions and an unchanged next entrance."""
    rest = original[len(trial):]
    if rest and entrance != rest[0].entrance:
        return None
    if not rest and trial[-1].level != LAST_LEVEL:
        return None
    old = sum(part.frames + part.wait for part in original[:len(trial)])
    new = sum(part.frames + part.wait for part in trial)
    if new >= old:
        return None
    return [*trial, *rest]


def candidates(part):
    holds = " ".join(f"{hold.keys or '-'}*{hold.frames}" for hold in part.holds)
    changes = "\n".join(f"{start} {length}" for start, length in cuts(part))
    output = subprocess.run(
        [CUTS, level_file(part.level)],
        input=f"{part.entrance}\n{holds}\n{changes}",
        text=True,
        stdout=subprocess.PIPE,
        check=True,
    )
    return [replace(part, holds=tuple(route)) for route in read_routes(output.stdout)]


def try_cut(game, moment, options, original, candidate):
    """Allow a changed entrance for one level, replaying its recorded inputs too."""
    trial = [candidate]
    for size in (1, 2):
        segment = game.play(moment, [*keys_of(trial), Hold("", 1)])
        game.forget(segment.end)
        try:
            check_run(trial, segment.pictures)
            if size == len(original):
                return splice(original, trial, "")
            following = original[size]
            start = sum(part.frames + part.wait for part in trial[:-1])
            entry = find_entrance(segment.pictures[start:], level=following.level)
            if entry.frames_before_the_level != trial[-1].frames + trial[-1].wait:
                return None
            entrance = describe_entrance(entry, options)
        except (BrokenRun, NeverEntered):
            return None
        improved = splice(original, trial, entrance)
        if improved:
            return improved
        trial.append(replace(following, entrance=entrance))
    return None


def shorten(game, run, proposals, limit):
    levels = list(run.levels)
    previous = game.beginning
    pending = 0
    for index, choices in enumerate(proposals, start=1):
        print(f"level {levels[index].level}: {len(choices)} candidates", flush=True)
        if not choices or monotonic() >= limit:
            continue
        reached = game.play(previous, keys_of(levels[pending:index]))
        if previous is not game.beginning:
            game.forget(previous)
        previous = reached.end
        pending = index
        for candidate in choices:
            if monotonic() >= limit:
                break
            if candidate.entrance != levels[index].entrance:
                continue
            improved = try_cut(game, previous, run.options, levels[index:], candidate)
            if improved:
                levels[index:] = improved
                break
    if previous is not game.beginning:
        game.forget(previous)
    return replace(run, levels=tuple(levels))


def proposals_for(levels, search, workers, limit):
    """Run independent Rust processes in batches. Ruffle must consume their answers in route order."""
    with ThreadPoolExecutor(max_workers=workers) as pool:
        for batch in batched(levels, workers):
            if monotonic() >= limit:
                return
            yield from pool.map(search, batch)


def main(seconds, dry_run, workers):
    run = read_run(ROUTE)
    if "noeffect" not in run.options or run.levels[-1].level != LAST_LEVEL:
        raise ValueError("need a complete speedrun without objects")
    levels = run.levels[1:]
    if dry_run:
        count = sum(1 for part in levels for _ in cuts(part))
        work = sum(part.frames - start - 1 for part in levels for start, _ in cuts(part))
        print(f"{len(levels)} levels, {count} cuts, at most {work} Rust frames after the reference replay")
        return
    start = monotonic()
    limit = start + seconds
    proposals = proposals_for(levels, candidates, workers, limit)
    with RealGame(
        prepare(run.options), watched=WATCHED_BETWEEN_LEVELS, time_of_the_first_roll=run.time_of_the_first_roll
    ) as game:
        best = shorten(game, run, proposals, limit)
        gain = frames(run) - frames(best)
        if gain > 0:
            replay = game.play_for_good(keys_of(best.levels))
            check_run(best.levels, replay.pictures)
            if not OUTPUT.exists() or frames(read_run(OUTPUT)) > frames(best):
                write_run(best, OUTPUT)
                print(f"Wrote {OUTPUT}")
        print(f"{gain} frames saved in {monotonic() - start:.1f} seconds")


def frames(run):
    return sum(part.frames + part.wait for part in run.levels)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--seconds", type=int, default=720, help="soft search budget before final verification")
    parser.add_argument("--dry-run", action="store_true")
    parser.add_argument("--workers", type=int, default=4, help="parallel Rust processes")
    arguments = parser.parse_args()
    if min(arguments.seconds, arguments.workers) < 1:
        parser.error("seconds and workers must be positive")
    main(**vars(arguments))
