"""Looks for a quicker end of an order in the real game, when the fast game does not know its keys or its rules.

The real game is slow, so this only removes a few keys in a row, near the end.
"""

from collections.abc import Callable, Sequence
from dataclasses import dataclass
from itertools import batched
from typing import Protocol

from inputs import joined
from real_game import CONTINUATIONS_AT_ONCE, Continuation, Hold, Moment, Picture, Played

LONGEST_CUT = 8
FRAMES_THAT_MAY_BE_CUT = 300
FRAMES_BETWEEN_MOMENTS = 25
ONCE_THE_KEYS_ARE_RELEASED = Hold("", 10)
"""Igor may still be on his way to the crystal."""


class PlaysContinuations(Protocol):
    def play(self, start: Moment, holds: Sequence[Hold]) -> Played: ...
    def play_all(self, continuations: Sequence[Continuation]) -> list[Played]: ...
    def forget(self, moment: Moment) -> None: ...


@dataclass(frozen=True)
class Cut:
    start: int
    length: int


def distinct_cuts(frames: Sequence[Hold], *, first: int, longest: int) -> list[Cut]:
    """To cut one frame later gives the same keys, unless the key before the cut differs from the last one cut."""
    return [
        Cut(start, length)
        for length in range(1, longest + 1)
        for start in range(first, len(frames) - length + 1)
        if start == first or frames[start - 1] != frames[start + length - 1]
    ]


def first_frame_that_may_be_cut(frames: Sequence[Hold]) -> int:
    """Without one of the frames that change the clock, Ruffle would try to catch up, for days in some orders."""
    after_the_last_own_duration = max(
        (place for place, frame in enumerate(frames, start=1) if frame.milliseconds is not None), default=0
    )
    return max(after_the_last_own_duration, len(frames) - FRAMES_THAT_MAY_BE_CUT)


def cut_keys(frames: Sequence[Hold], cut: Cut) -> list[Hold]:
    return [*frames[: cut.start], *frames[cut.start + cut.length :]]


def quickest_end(
    game: PlaysContinuations,
    level_start: Moment,
    holds: Sequence[Hold],
    frames_until_the_goal: Callable[[Sequence[Picture]], int],
    refusals: tuple[type[Exception], ...],
) -> tuple[Hold, ...] | None:
    """The same keys from the start of the level, without some of the last ones. Nothing if none is quicker."""
    frames = [Hold(hold.keys, 1, hold.milliseconds) for hold in holds for _ in range(hold.frames)]
    pictures, moments = _play_the_end_step_by_step(game, level_start, frames)
    usual_end = game.play(moments[len(frames)], [ONCE_THE_KEYS_ARE_RELEASED])
    game.forget(usual_end.end)
    quickest, fewest_frames = None, frames_until_the_goal([*pictures, *usual_end.pictures])
    first = first_frame_that_may_be_cut(frames)
    for cuts in batched(distinct_cuts(frames, first=first, longest=LONGEST_CUT), CONTINUATIONS_AT_ONCE):
        known = [max(frame for frame in moments if frame <= cut.start) for cut in cuts]
        ends = [
            Continuation(moments[frame], joined([*cut_keys(frames, cut)[frame:], ONCE_THE_KEYS_ARE_RELEASED]))
            for frame, cut in zip(known, cuts, strict=True)
        ]
        for frame, cut, played in zip(known, cuts, game.play_all(ends), strict=True):
            game.forget(played.end)
            try:
                frames_needed = frames_until_the_goal([*pictures[:frame], *played.pictures])
            except refusals:
                continue
            if frames_needed < fewest_frames:
                quickest, fewest_frames = cut, frames_needed
    return tuple(joined(cut_keys(frames, quickest))) if quickest else None


def _play_the_end_step_by_step(
    game: PlaysContinuations, level_start: Moment, frames: Sequence[Hold]
) -> tuple[list[Picture], dict[int, Moment]]:
    """All the pictures, and the moments from which a cut can be played."""
    first = first_frame_that_may_be_cut(frames)
    beginning = game.play(level_start, joined(frames[:first]))
    pictures, moments = [*beginning.pictures], {first: beginning.end}
    for start in range(first, len(frames), FRAMES_BETWEEN_MOMENTS):
        played = game.play(moments[start], joined(frames[start : start + FRAMES_BETWEEN_MOMENTS]))
        pictures += played.pictures
        moments[min(start + FRAMES_BETWEEN_MOMENTS, len(frames))] = played.end
    return pictures, moments
