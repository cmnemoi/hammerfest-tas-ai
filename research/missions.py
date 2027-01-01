"""Measure time to a fixed target from bare entrances. One JSON line per paired trial."""

import argparse
import json
import subprocess
from pathlib import Path
from time import perf_counter

ROOT = Path(__file__).resolve().parents[1]
ENGINE = ROOT / "fast-game"
BIN = ENGINE / "target/release"
MAPS = ROOT / "hammerfest-tas/games/hammerfest-deluxe/src/levels/adventure"


def plans(level, seed, target, goals):
    command = [str(BIN / "mission"), str(level), "1500", str(target), str(seed)]
    return [*command, "200", *goals], [*command, "4,16,64,200", *goals]


def compare(reference, adaptive, target):
    before, baseline_seconds = reference
    after, seconds = adaptive
    baseline_hit = before is not None and before <= target
    hit = after is not None and after <= target
    return {
        "baseline_frames": before,
        "baseline_seconds": baseline_seconds,
        "baseline_hit": baseline_hit,
        "frames": after,
        "seconds": seconds,
        "hit": hit,
        "speedup": baseline_seconds / seconds if hit and baseline_hit else None,
    }


def timed(command, entrance, timeout):
    start = perf_counter()
    try:
        process = subprocess.run(
            command, input=entrance, text=True, stdout=subprocess.PIPE, check=True, timeout=timeout
        )
    except subprocess.TimeoutExpired:
        return None, perf_counter() - start
    frames = [int(line.split()[1]) for line in process.stdout.splitlines()]
    return min(frames, default=None), perf_counter() - start


def main(args):
    entrances = (ENGINE / "bench/entrances.txt").read_text().splitlines()
    for index, entrance in enumerate(entrances):
        number = int(entrance.split()[1])
        if args.level is not None and number != args.level:
            continue
        level = MAPS / f"level{number:03}.lvl"
        for seed in args.seeds:
            before, after = plans(level, seed, args.target, args.goals)
            if args.production:
                before = [str(BIN / "find_routes"), str(level), "14", "24", str(seed)]
            commands = [before, after]
            if (index + seed) % 2:
                commands.reverse()
            row = dict(index=index, level=number, seed=seed, target=args.target, goals=args.goals, baseline=before)
            if not args.dry_run:
                measurements = {tuple(command): timed(command, entrance, args.timeout) for command in commands}
                reference = measurements[tuple(before)]
                adaptive = measurements[tuple(after)]
                row.update(compare(reference, adaptive, args.target))
            print(json.dumps(row), flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("target", type=int)
    parser.add_argument("goals", nargs="+")
    parser.add_argument("--level", type=int)
    parser.add_argument("--seeds", type=int, nargs="+", default=[1, 5, 9])
    parser.add_argument("--timeout", type=float, default=600)
    parser.add_argument("--production", action="store_true")
    parser.add_argument("--dry-run", action="store_true")
    arguments = parser.parse_args()
    if arguments.production and arguments.goals != ["exit"]:
        parser.error("find_routes only supports exit")
    main(arguments)
