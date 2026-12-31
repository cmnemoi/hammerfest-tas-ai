"""Films the run of tas/route.json in the real game, at its own speed, or an order of Les derniers ordres.

It needs a Vulkan driver: a software one works, set VK_ICD_FILENAMES to its json file.

Usage: film_run.py VIDEO.mp4 [--order]
"""

import argparse
import subprocess
import tempfile
from collections.abc import Collection, Sequence
from concurrent.futures import ThreadPoolExecutor
from functools import partial
from itertools import pairwise
from pathlib import Path

import order
from game_files import DERNIERS_ORDRES, HAMMERFEST_DELUXE, Contree, prepare
from real_game import FRAMES_AFTER_THE_CLICK, FRAMES_BEFORE_THE_MENU, SIMULATOR, Hold
from run import ROUTE, Run, keys_of, read_run

FRAMES_PER_SECOND = 40
FILMED_AT_ONCE = 4
CLICK_ON_PLAY = "c210,260"
WITH_PICTURES = "1"
LONGEST_ERROR = 500


class FilmingFailed(Exception):
    pass


def film_orders(holds: Sequence[Hold], filmed: Collection[int], folder: Path) -> list[str]:
    """Plays from the beginning of the run, whose first frame is number 1, and pictures some frames."""
    orders, held = [], ""
    keys_at_each_frame = [hold.keys for hold in holds for _ in range(hold.frames)]
    for frame, keys in enumerate(keys_at_each_frame, start=1):
        if filmed and frame > max(filmed):
            break
        orders += [f"-{key}" for key in held if key not in keys]
        orders += [f"+{key}" for key in keys if key not in held]
        orders.append("1")
        if frame in filmed:
            orders.append(f"!{folder}/{frame:05}.png")
        held = keys
    return orders


def shares(frames: int, count: int) -> list[range]:
    ends = [round(frames * share / count) for share in range(count + 1)]
    return [range(start + 1, end + 1) for start, end in pairwise(ends)]


def film(video: Path, route: Path, contree: Contree) -> None:
    run = read_run(route)
    with tempfile.TemporaryDirectory(dir=video.parent) as folder:
        film_part = partial(take_pictures, run, contree, folder=Path(folder))
        with ThreadPoolExecutor(FILMED_AT_ONCE) as workers:
            list(workers.map(film_part, shares(sum(hold.frames for hold in keys_of(run.levels)), FILMED_AT_ONCE)))
        encode(Path(folder), video)


def take_pictures(run: Run, contree: Contree, filmed: Collection[int], folder: Path) -> None:
    game = [*SIMULATOR, str(prepare(run.options, contree)), str(run.time_of_the_first_roll), WITH_PICTURES]
    start = [str(FRAMES_BEFORE_THE_MENU), CLICK_ON_PLAY, str(FRAMES_AFTER_THE_CLICK)]
    orders = film_orders(keys_of(run.levels), filmed, folder)
    played = subprocess.run([*game, *start, *orders], check=False, stderr=subprocess.PIPE)
    if played.returncode != 0:
        raise FilmingFailed(played.stderr.decode()[-LONGEST_ERROR:])


def encode(pictures: Path, video: Path) -> None:
    reads = ["-framerate", str(FRAMES_PER_SECOND), "-start_number", "1", "-i", f"{pictures}/%05d.png"]
    even_size = ["-vf", "scale=trunc(iw/2)*2:trunc(ih/2)*2"]
    writes = ["-c:v", "libx264", "-pix_fmt", "yuv420p", "-crf", "20", "-movflags", "+faststart", str(video)]
    subprocess.run(["ffmpeg", "-v", "error", "-y", *reads, *even_size, *writes], check=True)


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("video", type=Path)
    parser.add_argument("--order", action="store_true", help="film the order 15.11.1 instead of the run")
    chosen = parser.parse_args()
    route, contree = (order.ROUTE, DERNIERS_ORDRES) if chosen.order else (ROUTE, HAMMERFEST_DELUXE)
    film(chosen.video.resolve(), route, contree)


if __name__ == "__main__":
    main()
