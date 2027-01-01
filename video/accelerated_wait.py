"""Shows the waits that last for days: the picture stands still for a few seconds, while a counter says how long the game waits.

libTAS records such a wait as one picture, so the film would otherwise hide it.
"""

from collections.abc import Sequence
from dataclasses import dataclass
from pathlib import Path

from libtas_movie import FRAMES_PER_SECOND
from PIL import Image, ImageDraw, ImageFont

LONGEST_FRAME_FILMED = 60_000
"""In milliseconds. A run that waits for days would fill the disk with the same picture."""
PICTURES_OF_ALL_THE_WAITS = 5 * FRAMES_PER_SECOND
SHARE_OF_THE_COUNT = 0.8
"""The counter then stands still, so that everyone can read how long the game has waited."""
MENTION = "attente accélérée"
FONT = "DejaVuSans-Bold.ttf"
SIZE_OF_THE_CAPTION = (420, 90)
TOP_OF_THE_CAPTION = 215
SHADE = (0, 0, 0, 200)
MILLISECONDS_PER_HOUR = 3_600_000
HOURS_PER_DAY = 24


@dataclass(frozen=True)
class Wait:
    picture: int
    """The picture that libTAS recorded just before the wait, and that stays on the screen."""
    added_pictures: int
    waited_before: int
    """In milliseconds, in the waits before this one."""
    waited_after: int

    @property
    def counters(self) -> list[str]:
        """What the counter says on each added picture."""
        counted = SHARE_OF_THE_COUNT * self.added_pictures
        shares = [min(1, number / counted) for number in range(1, self.added_pictures + 1)]
        return [in_days(self.waited_before + int(share * (self.waited_after - self.waited_before))) for share in shares]


def is_a_wait_of_days(milliseconds: int) -> bool:
    return milliseconds > LONGEST_FRAME_FILMED


def waits_of(lengths: Sequence[int]) -> list[Wait]:
    """The waits among the frames of a movie, whose lengths are in milliseconds."""
    total = sum(filter(is_a_wait_of_days, lengths))
    waits, waited = [], 0
    for frame, length in enumerate(lengths):
        if is_a_wait_of_days(length):
            pictures = max(1, round(PICTURES_OF_ALL_THE_WAITS * length / total))
            waits.append(Wait(frame, pictures - 1, waited, waited + length))
            waited += length
    return waits


def in_days(milliseconds: int) -> str:
    days, hours = divmod(milliseconds // MILLISECONDS_PER_HOUR, HOURS_PER_DAY)
    return f"{days} {'jours' if days > 1 else 'jour'} {hours} h"


def filters_that_show(waits: Sequence[Wait], folder: Path) -> list[str]:
    """What ffmpeg needs, after the recording, to hold the picture of each wait under its counter, in silence."""
    shown = [wait for wait in waits if wait.added_pictures]
    if not shown:
        return []
    captions, pictures, sounds = [], ["[0:v]null[film0]"], []
    added, heard = 0, 0
    for number, wait in enumerate(shown, start=1):
        captions += ["-framerate", str(FRAMES_PER_SECOND), "-i", str(draw_captions(wait, folder / f"wait{number}"))]
        held = wait.picture + added
        pictures.append(
            f"[film{number - 1}]loop=loop={wait.added_pictures}:size=1:start={held},"
            f"setpts=N/{FRAMES_PER_SECOND}/TB[held{number}]"
        )
        pictures.append(f"[{number}:v]setpts=(N+{held + 1})/{FRAMES_PER_SECOND}/TB[counter{number}]")
        pictures.append(f"[held{number}][counter{number}]overlay=0:{TOP_OF_THE_CAPTION}:eof_action=pass[film{number}]")
        until = (wait.picture + 1) / FRAMES_PER_SECOND
        silence = wait.added_pictures / FRAMES_PER_SECOND
        sounds.append(f"[0:a]atrim={heard}:{until},asetpts=PTS-STARTPTS,apad=pad_dur={silence}[sound{number - 1}]")
        added, heard = added + wait.added_pictures, until
    sounds.append(f"[0:a]atrim={heard},asetpts=PTS-STARTPTS[sound{len(shown)}]")
    parts = "".join(f"[sound{number}]" for number in range(len(sounds)))
    joined = f"{parts}concat=n={len(sounds)}:v=0:a=1[sound]"
    graph = ";".join([*pictures, *sounds, joined])
    return [*captions, "-filter_complex", graph, "-map", f"[film{len(shown)}]", "-map", "[sound]"]


def draw_captions(wait: Wait, folder: Path) -> Path:
    """One drawing per added picture. Gives back how ffmpeg names them all."""
    folder.mkdir()
    large, small = ImageFont.truetype(FONT, 32), ImageFont.truetype(FONT, 18)
    for number, counter in enumerate(wait.counters):
        caption = Image.new("RGBA", SIZE_OF_THE_CAPTION, SHADE)
        drawn = ImageDraw.Draw(caption)
        drawn.text((210, 32), counter, font=large, anchor="mm", fill="white")
        drawn.text((210, 68), MENTION, font=small, anchor="mm", fill="white")
        caption.save(folder / f"{number:05}.png")
    return folder / "%05d.png"
