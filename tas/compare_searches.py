"""Says whether a guess of the search passes the bench.

Usage: compare_searches.py BEFORE.txt AFTER.txt, both written by fast-game's bench_search.
"""

import sys
from collections import defaultdict
from dataclasses import dataclass
from pathlib import Path
from statistics import median, median_low

FRAMES_WITHOUT_ANY_ROUTE = 900
"""As much as the longest route that the bench accepts."""

type Case = tuple[str, str, str]


@dataclass(frozen=True)
class LevelComparison:
    level: str
    before: list[int | None]
    after: list[int | None]

    @property
    def is_lost(self) -> bool:
        return any(self.before) and not any(self.after)

    def describe(self) -> str:
        medians = [median_low(map(_frames_or_worst, frames)) for frames in (self.before, self.after)]
        change = f"{medians[1] - medians[0]:+}" if any(self.before) or any(self.after) else ""
        cells = [
            _describe_searches(frames, middle)
            for frames, middle in zip((self.before, self.after), medians, strict=True)
        ]
        return f"| {self.level} | {cells[0]} | {cells[1]} | {change} |"


@dataclass(frozen=True)
class Comparison:
    levels: list[LevelComparison]
    median_change: float

    @property
    def levels_lost(self) -> list[str]:
        return [level.level for level in self.levels if level.is_lost]

    @property
    def is_kept(self) -> bool:
        return self.median_change < 0 and not self.levels_lost


def compare(before: str, after: str) -> Comparison:
    """The same searches with and without the guess, in frames."""
    pairs = _read(before), _read(after)
    if pairs[0].keys() != pairs[1].keys():
        raise ValueError("these are not the same searches")
    by_level: dict[str, list[Case]] = defaultdict(list)
    for case in pairs[0]:
        by_level[case[0]].append(case)
    levels = [
        LevelComparison(level, *([frames[case] for case in cases] for frames in pairs))
        for level, cases in sorted(by_level.items())
    ]
    changes = [
        _frames_or_worst(frames_after) - _frames_or_worst(frames_before)
        for frames_before, frames_after in ((pairs[0][case], pairs[1][case]) for case in pairs[0])
        if frames_before or frames_after
    ]
    return Comparison(levels, median(changes) if changes else 0)


def describe(comparison: Comparison) -> str:
    lines = ["| level | before | after | change |", "|---|---|---|---|"]
    lines += [level.describe() for level in comparison.levels]
    lost = ", ".join(comparison.levels_lost) or "none"
    verdict = "kept" if comparison.is_kept else "refused"
    lines += ["", f"median change {comparison.median_change:+} frames, levels lost: {lost} -> {verdict}"]
    return "\n".join(lines)


def _read(measures: str) -> dict[Case, int | None]:
    searches = (line.split() for line in measures.splitlines())
    return {
        (level, entrance, seed): None if frames == "-" else int(frames) for level, entrance, seed, frames in searches
    }


def _frames_or_worst(frames: int | None) -> int:
    return FRAMES_WITHOUT_ANY_ROUTE if frames is None else frames


def _describe_searches(frames: list[int | None], middle: int) -> str:
    found = sum(one is not None for one in frames)
    shown = "-" if middle == FRAMES_WITHOUT_ANY_ROUTE else middle
    return f"{shown} ({found}/{len(frames)})"


if __name__ == "__main__":
    print(describe(compare(*(Path(name).read_text() for name in sys.argv[1:3]))))
