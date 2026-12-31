"""Films the speedrun or the order 15.11.1 with its sound: libTAS plays the movie in Ruffle and records both.

It writes the libTAS movie next to the route, then the film in build/films. It needs libTAS, Xvfb, ffmpeg
and a Vulkan driver: a software one works.

Usage: film_with_sound.py {speedrun,order}...
"""

import argparse
import http.server
import json
import os
import subprocess
import tempfile
import threading
from collections.abc import Iterator
from contextlib import contextmanager
from dataclasses import dataclass
from datetime import UTC, datetime, timedelta
from functools import partial
from pathlib import Path

import order
import run as speedrun
from game_files import DERNIERS_ORDRES, HAMMERFEST_DELUXE, RUN_ID, Contree, prepare
from hftas.ruffle import Launch, libtas_command
from libtas_movie import FRAMES_PER_SECOND, clock_at_the_launch, movie_of, write_movie
from run import Run, keys_of, read_run
from setup import RUFFLE_WITH_A_WINDOW

BUILD = Path(__file__).resolve().parents[1] / "build"
SCREEN = "1024x768x24"
LONGEST_ERROR = 1000


class FilmingFailed(Exception):
    pass


@dataclass(frozen=True)
class Film:
    name: str
    route: Path
    contree: Contree


FILMS = {
    "speedrun": Film("speedrun", speedrun.ROUTE, HAMMERFEST_DELUXE),
    "order": Film(order.ROUTE.stem, order.ROUTE, DERNIERS_ORDRES),
}


def make(film: Film) -> Path:
    run, movie = read_run(film.route), movie_of(film.route)
    write_movie(run, movie)
    video = BUILD / "films" / f"{film.name}.mp4"
    video.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=video.parent) as folder:
        recorded = record(run, movie, film.contree, Path(folder))
        subprocess.run(mp4_without_the_menu(recorded, run, video), check=True)
    return video


def record(run: Run, movie: Path, contree: Contree, folder: Path) -> Path:
    """Plays the whole movie, with the settings of libTAS and the recording in this folder."""
    settings_of_libtas(folder)
    files = prepare(run.options, contree)
    clock = datetime(1970, 1, 1, tzinfo=UTC) + timedelta(microseconds=clock_at_the_launch(run))
    with served(files) as url, virtual_screen() as display:
        launch = Launch(url, json.loads((files / f"api/v1/runs/{RUN_ID}.json").read_text()), clock_start=clock)
        libtas, *game = libtas_command("libTAS", str(RUFFLE_WITH_A_WINDOW), launch, encode=True)
        command = [libtas, "--non-interactive", "--read", str(movie), "--dump", str(folder / "part.mkv"), *game]
        environment = {**os.environ, "DISPLAY": display, "HOME": str(folder), "QT_QPA_PLATFORM": "xcb"}
        environment.pop("WAYLAND_DISPLAY", None)
        played = subprocess.run(command, env=environment, capture_output=True, text=True, check=False)
    if played.returncode != 0:
        raise FilmingFailed(played.stderr[-LONGEST_ERROR:])
    return longest_part(folder)


def settings_of_libtas(home: Path) -> None:
    folder = home / ".config/libTAS"
    folder.mkdir(parents=True)
    (folder / "libTAS.ini").write_text("[General]\nallow_downloads=0\n")
    (folder / f"{RUFFLE_WITH_A_WINDOW.name}.ini").write_text(f"[shared]\nvideo_framerate={FRAMES_PER_SECOND}\n")


@contextmanager
def served(folder: Path) -> Iterator[str]:
    """Serves the files of the game as the Eternalfest server would."""

    class Answers(http.server.SimpleHTTPRequestHandler):
        def do_POST(self) -> None:
            self.rfile.read(int(self.headers.get("Content-Length") or 0))
            self.do_GET()

        def log_message(self, *_: object) -> None:
            pass

    with http.server.ThreadingHTTPServer(("127.0.0.1", 0), partial(Answers, directory=str(folder))) as server:
        threading.Thread(target=server.serve_forever, daemon=True).start()
        try:
            yield f"http://127.0.0.1:{server.server_address[1]}"
        finally:
            server.shutdown()


@contextmanager
def virtual_screen() -> Iterator[str]:
    """A screen without a window manager, which would change the size of the game."""
    reads, writes = os.pipe()
    screen = subprocess.Popen(
        ["Xvfb", "-displayfd", str(writes), "-screen", "0", SCREEN], pass_fds=[writes], stderr=subprocess.DEVNULL
    )
    os.close(writes)
    try:
        with os.fdopen(reads) as number:
            yield f":{number.readline().strip()}"
    finally:
        screen.terminate()
        screen.wait()


def longest_part(folder: Path) -> Path:
    """libTAS starts another file when the window takes its size, a few frames after the launch."""
    parts = sorted(folder.glob("part*.mkv"), key=lambda part: part.stat().st_size)
    if not parts:
        raise FilmingFailed("libTAS recorded nothing")
    return parts[-1]


def mp4_without_the_menu(recorded: Path, run: Run, video: Path) -> list[str]:
    """The recording ends with the run, so its start is counted from the end."""
    seconds = sum(hold.frames for hold in keys_of(run.levels)) / FRAMES_PER_SECOND
    picture = ["-c:v", "libx264", "-crf", "18", "-pix_fmt", "yuv420p"]
    sound = ["-c:a", "aac", "-b:a", "192k"]
    reads = ["-sseof", str(-seconds), "-i", str(recorded)]
    return ["ffmpeg", "-v", "error", "-y", *reads, *picture, *sound, "-movflags", "+faststart", str(video)]


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("films", nargs="+", choices=FILMS)
    for name in parser.parse_args().films:
        print(make(FILMS[name]))


if __name__ == "__main__":
    main()
