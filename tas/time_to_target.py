"""Says how long the search takes to find a good route, and not only how good its routes are after a given time.

Usage: time_to_target.py REFERENCE.txt SECONDS_PER_SEARCH BEFORE.txt AFTER.txt, all written by fast-game's bench_search.

The target of each entrance is the median route of the reference. Searches that miss it have to be started again with
another seed: the time to the target is the time of one search divided by the share of those that reach it.
"""

import sys
from collections import defaultdict
from collections.abc import Mapping
from pathlib import Path
from statistics import geometric_mean, median_low

from compare_searches import frames_or_worst, read_searches

type Times = dict[str, float | None]
"""In seconds for each level, or nothing when no search reaches the target."""


def times_to_target(reference: str, searches: str, *, seconds_per_search: float) -> Times:
    targets = _targets(reference)
    successes: dict[str, list[bool]] = defaultdict(list)
    for (level, entrance, _), frames in read_searches(searches).items():
        if (level, entrance) not in targets:
            raise ValueError(f"the reference has no search from entrance {entrance}")
        successes[level].append(frames is not None and frames <= targets[level, entrance])
    return {
        level: seconds_per_search * len(reached) / sum(reached) if any(reached) else None
        for level, reached in sorted(successes.items())
    }


def _targets(reference: str) -> dict[tuple[str, str], int]:
    frames_by_entrance: dict[tuple[str, str], list[int]] = defaultdict(list)
    for (level, entrance, _), frames in read_searches(reference).items():
        frames_by_entrance[level, entrance].append(frames_or_worst(frames))
    return {place: median_low(all_frames) for place, all_frames in frames_by_entrance.items()}


def describe(times: Mapping[str, Times]) -> str:
    (before_name, before), (after_name, after) = times.items()
    lines = [f"| level | {before_name} | {after_name} |", "|---|---|---|"]
    lines += [f"| {level} | {_seconds(before[level])} | {_seconds(after[level])} |" for level in before]
    ratios = [before[level] / after[level] for level in before if before[level] and after[level]]
    if ratios:
        gain = f"{geometric_mean(ratios):.1f} times as quick as {before_name} on the levels that both reach"
        lines += ["", f"{after_name}: {gain}"]
    return "\n".join(lines)


def _seconds(time: float | None) -> str:
    return "never" if time is None else f"{time:.1f} s"


if __name__ == "__main__":
    reference, seconds, *compared = sys.argv[1:]
    print(
        describe(
            {
                Path(name).stem: times_to_target(
                    Path(reference).read_text(), Path(name).read_text(), seconds_per_search=float(seconds)
                )
                for name in compared
            }
        )
    )
