"""Takes a picture of every frame of our level 10 in the real game, for compare_with_record.py.

Needs a Vulkan driver: a software one works, set VK_ICD_FILENAMES to its json file.

Usage: film_real_level10.py OUTPUT_FOLDER
"""
import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tas"))
from runner_keys import on as keys_of_the_runner

KEYS = "SULDR"
START_TIME = "1791142419001000"
START_GAME = ["100", "c210,260", "1"]
FIRST_PLAYED_FRAME = 101
WAIT_BEFORE_LEVEL_0 = 18
LEVEL_0_IN_THE_VIDEO = 4.4
LEVEL_0_FRAMES = 79
VIDEO_FRAMES_PER_SECOND, RUNNER_FRAMES_PER_SECOND = 30, 39.5
LEVEL_10_STARTS = 228
LEVEL_10_ENDS = 355
FRAMES_FROM_EXIT_TO_LEVEL_10 = 58


def keys_in_the_video(seconds: float) -> str:
    held = keys_of_the_runner[round(seconds * VIDEO_FRAMES_PER_SECOND)]
    return "".join(key for key, is_held in zip(KEYS, held, strict=True) if is_held)


def keys_of_the_run() -> list[str]:
    level_0 = [keys_in_the_video(LEVEL_0_IN_THE_VIDEO + n / RUNNER_FRAMES_PER_SECOND) for n in range(LEVEL_0_FRAMES)]
    keys = [""] * WAIT_BEFORE_LEVEL_0 + level_0
    keys += [""] * (LEVEL_10_STARTS - FIRST_PLAYED_FRAME - len(keys))
    for held, frames in json.loads((ROOT / "tas/level10.json").read_text())["seq"]:
        keys += [held] * frames
    return keys


def script(folder: Path) -> list[str]:
    commands, held = list(START_GAME), ""
    for frame, keys in enumerate(keys_of_the_run(), start=FIRST_PLAYED_FRAME + 1):
        commands += [f"+{key}" for key in keys if key not in held]
        commands += [f"-{key}" for key in held if key not in keys]
        commands.append("1")
        if LEVEL_10_STARTS - FRAMES_FROM_EXIT_TO_LEVEL_10 < frame < LEVEL_10_ENDS + 1:
            commands.append(f"!{folder}/{frame:04d}.png")
        held = keys
    return [*commands, "?#0::#0::GameManager::SELF::current::world::currentId"]


def main(output: str):
    folder = Path(output)
    folder.mkdir(parents=True, exist_ok=True)
    build = ROOT / "build"
    with_pictures = "1"
    command = [str(build / "tasprobe"), str(build / "www"), START_TIME, with_pictures, *script(folder)]
    print(subprocess.run(command, capture_output=True, text=True, check=True).stdout.strip())


if __name__ == "__main__":
    main(*sys.argv[1:])
