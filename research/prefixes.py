"""Enumerate polish mutations on fixed routes. Counts inputs, never predicts game outcomes."""

import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
STRIDES = (1, 8, 16, 32, 64)


def trials(keys, choices):
    for place, key in enumerate(keys):
        for length in range(1, 13):
            end = min(len(keys), place + length)
            before, after = keys[:place], keys[end:]
            fill = (key,) * (end - place)
            yield before + after, len(choices)
            yield before + fill + keys[place:], len(choices)
            yield before + fill + after, len(choices)
            for choice in choices:
                yield before + (choice,) * (end - place) + after, 1


def skipped(keys, changed, stride):
    common = next((frame for frame, pair in enumerate(zip(keys, changed)) if pair[0] != pair[1]), len(changed))
    if common >= len(keys) or not changed:
        return len(keys)
    return min(common, len(changed) - 1) // stride * stride


def measure(keys, choices):
    totals = dict.fromkeys(STRIDES, 0)
    weight_sum = 0
    for changed, weight in trials(keys, choices):
        prefix = skipped(keys, changed, 1)
        for stride in STRIDES:
            saved = prefix if prefix == len(keys) else prefix // stride * stride
            totals[stride] += saved * weight
        weight_sum += weight
    return [total / weight_sum for total in totals.values()]


def canonical(held):
    return "".join(sorted(held.replace("-", "")))


def main():
    source = (ROOT / "fast-game/src/search.rs").read_text()
    actions = source.split("const CHOICES:", 1)[1].split("=", 1)[1].split(";", 1)[0]
    choices = [canonical(action) for action in re.findall(r'"([LURDS-]+)"', actions)]
    if not choices:
        raise ValueError("could not read CHOICES")
    levels = json.loads((ROOT / "tas/route.json").read_text())["levels"]
    print("level frames", *STRIDES)
    totals = [0.0] * len(STRIDES)
    frames = 0
    for level in levels:
        if level["level"] < 10:
            continue
        keys = tuple(canonical(held) for held, count in level["holds"] for _ in range(count))
        averages = measure(keys, choices)
        print(level["level"], len(keys), *(round(value, 2) for value in averages))
        totals = [one + other for one, other in zip(totals, averages, strict=True)]
        frames += len(keys)
    print("sum", frames, *(round(value, 2) for value in totals))


if __name__ == "__main__":
    main()
