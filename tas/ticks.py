"""How long each frame of libTAS must last, for Ruffle to play the frames of the game as a run asks.

Ruffle plays a frame of the game each time that 25 ms have passed. When it is late, it plays several of them at once,
five at most, and the clock of the game stands still between them: these are the frames of 0 ms. It then forgets the
time that it could not catch up.
"""

from collections.abc import Iterable, Iterator, Sequence
from dataclasses import dataclass, replace

from real_game import MILLISECONDS_PER_FRAME, Hold

MOST_FRAMES_AT_ONCE = 5


class UnplayableFrames(Exception):
    pass


@dataclass(frozen=True)
class Tick:
    """A frame of libTAS."""

    keys: str
    milliseconds: int = MILLISECONDS_PER_FRAME
    frames_of_the_game: int = 1


def ticks_of(holds: Iterable[Hold]) -> list[Tick]:
    """The keys and the time of each frame of libTAS."""
    left_over = 0
    ticks = list(_played_at_once(holds))
    for number, tick in enumerate(ticks):
        late = left_over + tick.milliseconds
        played = min(late // MILLISECONDS_PER_FRAME, MOST_FRAMES_AT_ONCE)
        if played != tick.frames_of_the_game:
            raise UnplayableFrames(f"Ruffle plays {played} frames at the tick {number}, not {tick.frames_of_the_game}")
        left_over = late - played * MILLISECONDS_PER_FRAME
        if left_over >= MILLISECONDS_PER_FRAME:
            left_over = 0
    return ticks


def _played_at_once(holds: Iterable[Hold]) -> Iterator[Tick]:
    tick = None
    for hold in (each for each in holds for _ in range(each.frames)):
        if hold.milliseconds != 0:
            if tick:
                yield tick
            tick = Tick(hold.keys, MILLISECONDS_PER_FRAME if hold.milliseconds is None else hold.milliseconds)
        elif tick and tick.keys == hold.keys:
            tick = replace(tick, frames_of_the_game=tick.frames_of_the_game + 1)
        else:
            raise UnplayableFrames("the keys cannot change at a frame of 0 ms")
    if tick:
        yield tick


def lasts_as_usual(holds: Sequence[Hold]) -> bool:
    return all(hold.milliseconds is None for hold in holds)
