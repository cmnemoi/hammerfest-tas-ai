"""Photographs the silent levels of the real game without Igor or his enemies, for the page of the tool.

python rng-manip/photograph_levels.py (needs setup, and a Vulkan driver)
"""

import subprocess
import tempfile
from pathlib import Path

import game_files
from PIL import Image
from real_game import FRAMES_AFTER_THE_CLICK, FRAMES_BEFORE_THE_MENU, SIMULATOR, TIME_OF_THE_FIRST_ROLL
from record_levels import FRAMES_BEFORE_THE_GAME, GAME
from write_catalogue import SILENT_LEVELS
from write_pictures import PICTURES

MIDDLE_OF_THE_MENU = "c210,260"
IGOR = f"{GAME}::lists::4::0"
ENEMIES = [f"{GAME}::lists::16::{index}" for index in range(2)]
OUT_OF_SIGHT = "-300,-100"
LEFT_SIDE, RIGHT_SIDE = "20,200", "400,200"
FRAMES_TO_ENTER = 140
LEVEL_IN_THE_SCREEN = (10, 0, 410, 460)
"""Without the sides of the screen, the score, and the ground that no letter can reach."""


def photograph(level: int) -> Image.Image:
    """Igor cannot leave the screen: each half comes from a photograph where he is on the other side."""
    left_half, right_half = _photograph(level, igor_at=RIGHT_SIDE), _photograph(level, igor_at=LEFT_SIDE)
    middle = left_half.width // 2
    left_half.paste(right_half.crop((middle, 0, *right_half.size)), (middle, 0))
    return left_half


def _photograph(level: int, *, igor_at: str) -> Image.Image:
    game = game_files.prepare([], in_low_detail=True)
    last_level = SILENT_LEVELS[-1]
    with tempfile.TemporaryDirectory() as folder:
        photograph = Path(folder) / "screen.png"
        script = [
            str(FRAMES_BEFORE_THE_MENU),
            MIDDLE_OF_THE_MENU,
            str(FRAMES_AFTER_THE_CLICK + FRAMES_BEFORE_THE_GAME),
            # The first level that is entered shows the name of the place.
            *_entry_in(last_level if level != last_level else SILENT_LEVELS[0]),
            *_entry_in(level),
            *[f"={enemy}::moveTo={OUT_OF_SIGHT}" for enemy in ENEMIES],
            f"={IGOR}::moveTo={igor_at}",
            "1",
            f"!{photograph}",
        ]
        draws = "1"
        command = [*SIMULATOR, str(game), str(TIME_OF_THE_FIRST_ROLL), draws, *script]
        subprocess.run(command, check=True, capture_output=True)
        return Image.open(photograph).convert("RGB").crop(LEVEL_IN_THE_SCREEN)


def _entry_in(level: int) -> list[str]:
    return [f"={GAME}::goto={level}", str(FRAMES_TO_ENTER)]


if __name__ == "__main__":
    for level in SILENT_LEVELS:
        photograph(level).save(PICTURES / f"level-{level}.webp", quality=82, method=6)
