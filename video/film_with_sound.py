"""Films the runs of the project with their sound: libTAS plays the movie in Ruffle and records both.

It writes the libTAS movie and the text of the keys next to the route, then puts the film and a copy of both in
build/films. A run that the real game refuses, or a film that does not look like the real game, is an error: libTAS
ends without any error when Igor dies on the way.
It needs the simulator, libTAS, Xvfb, ffmpeg and a Vulkan driver: a software one works.

Usage: film_with_sound.py RUN...
"""

import argparse
import http.server
import json
import os
import shutil
import signal
import subprocess
import sys
import tempfile
import threading
import time
from collections.abc import Callable, Iterable, Iterator, Mapping
from concurrent.futures import ThreadPoolExecutor
from contextlib import contextmanager
from datetime import UTC, datetime, timedelta
from functools import partial
from pathlib import Path

import numpy as np
from convert_inputs import write_inputs
from film_run import FilmingFailed
from game_files import RUN_ID, Contree, prepare
from hftas.ruffle import Launch, libtas_command
from libtas_movie import FRAMES_BEFORE_THE_CLICK, FRAMES_PER_SECOND, clock_at_the_launch, movie_of, write_movie
from PIL import Image
from play import RUNS
from run import Run, keys_of, read_run
from setup import RUFFLE_WITH_A_WINDOW

BUILD = Path(__file__).resolve().parents[1] / "build"
SCREEN = "1024x768x24"
LONGEST_ERROR = 3000
SECONDS_TO_LAUNCH = 300
SECONDS_BETWEEN_TWO_LOOKS = 0.1
MOST_SECONDS_PER_SECOND_OF_THE_RUN = 4
FRAMES_OF_THE_ANSWERS = 40
MILLISECONDS_FOR_AN_ANSWER = 50
COMPARED_PICTURES = 12
SHADES_LOST_BY_THE_COMPRESSION = 40
MOST_DIFFERENT_POINTS = 0.02
"""A good film has 0.6 % of them at most. With a clock 100 ms late, the order ended with 12 %."""

type ComparedPicture = tuple[int, Image.Image, Image.Image]
"""A frame of the run, in the film and in the real game."""


class RecordingCrashed(FilmingFailed):
    """The game or libTAS crashes now and then, even with a run that they have already played well."""


def make(name: str) -> Path:
    kept = RUNS[name]
    run, movie = read_run(kept.route), movie_of(kept.route)
    write_movie(run, movie)
    video = BUILD / "films" / f"{name}.mp4"
    video.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=video.parent) as folder:
        encoded = Path(folder) / video.name
        photographs = {
            frame: Path(folder) / f"{frame:05}.png" for frame in compared_frames(length_of(run), COMPARED_PICTURES)
        }
        prepare(run.options, kept.contree)  # Now, or the two games would both write the same files.
        with ThreadPoolExecutor() as beside_the_recording:
            text = beside_the_recording.submit(write_inputs, kept, photographs)
            recorded = record_despite_a_crash(partial(record, run, movie, kept.contree), Path(folder))
            subprocess.run(mp4_without_the_menu(recorded, run, encoded), check=True)
        written = text.result()
        check_that_the_run_went_well(compared_pictures(encoded, photographs, Path(folder)))
        encoded.replace(video)
    for file in (movie, written):
        shutil.copy2(file, video.with_name(f"{name}{file.suffix}"))
    return video


def record_despite_a_crash(record: Callable[[Path], Path], folder: Path) -> Path:
    """Tries twice, each time in an empty folder: a crash leaves the start of a recording behind."""
    try:
        return record(Path(tempfile.mkdtemp(dir=folder)))
    except RecordingCrashed as crash:
        print(f"The recording crashed, so it starts again.\n{crash}", file=sys.stderr, flush=True)
        return record(Path(tempfile.mkdtemp(dir=folder)))


def record(run: Run, movie: Path, contree: Contree, folder: Path) -> Path:
    """Plays the whole movie, with the settings of libTAS and the recording in this folder."""
    settings_of_libtas(folder)
    files = prepare(run.options, contree)
    clock = datetime(1970, 1, 1, tzinfo=UTC) + timedelta(microseconds=clock_at_the_launch(run))
    with served(files) as url, virtual_screen() as display:
        launch = Launch(url, json.loads((files / f"api/v1/runs/{RUN_ID}.json").read_text()), clock_start=clock)
        libtas, *game = libtas_command("libTAS", str(RUFFLE_WITH_A_WINDOW), launch, encode=True)
        command = [libtas, "--non-interactive", "--read", str(movie), "--dump", str(folder / "part.mkv")]
        command += ["--lua", str(script_of_the_pace(folder)), *game]
        seconds = longest_recording(length_of(run))
        play_to_the_end(command, environment_of_libtas(folder, display), log=folder / "log", seconds=seconds)
    return longest_part(folder)


def longest_recording(frames: int) -> float:
    """In seconds."""
    return SECONDS_TO_LAUNCH + MOST_SECONDS_PER_SECOND_OF_THE_RUN * frames / FRAMES_PER_SECOND


def play_to_the_end(command: list[str], environment: Mapping[str, str], *, log: Path, seconds: float) -> None:
    """When the game cannot start, libTAS waits for it forever. When it ends well, ffmpeg still writes the recording."""
    deadline = time.monotonic() + seconds
    with log.open("w") as output:
        libtas = subprocess.Popen(
            command, env=environment, stdout=output, stderr=subprocess.STDOUT, start_new_session=True
        )
        try:
            failed = libtas.wait(timeout=seconds) != 0
            wait_for_the_programs_of(libtas.pid, deadline)
        except TimeoutError, subprocess.TimeoutExpired:
            os.killpg(libtas.pid, signal.SIGKILL)
            libtas.wait()
            failed = True
    if failed:
        raise RecordingCrashed(log.read_text(errors="replace")[-LONGEST_ERROR:])


def wait_for_the_programs_of(session: int, deadline: float) -> None:
    while has_programs(session):
        if time.monotonic() > deadline:
            raise TimeoutError
        time.sleep(SECONDS_BETWEEN_TWO_LOOKS)


def has_programs(session: int) -> bool:
    try:
        os.killpg(session, 0)
    except ProcessLookupError:
        return False
    return True


def environment_of_libtas(home: Path, display: str) -> dict[str, str]:
    kept = {name: value for name, value in os.environ.items() if name != "WAYLAND_DISPLAY"}
    own_settings = {"HOME": str(home), "XDG_CONFIG_HOME": str(home / ".config")}
    return {**kept, **own_settings, "DISPLAY": display, "QT_QPA_PLATFORM": "xcb"}


def settings_of_libtas(home: Path) -> None:
    folder = home / ".config/libTAS"
    folder.mkdir(parents=True)
    (folder / "libTAS.ini").write_text("[General]\nallow_downloads=0\n")
    (folder / f"{RUFFLE_WITH_A_WINDOW.name}.ini").write_text(f"[shared]\nvideo_framerate={FRAMES_PER_SECOND}\n")


def script_of_the_pace(folder: Path) -> Path:
    """The server answers by the clock on the wall: an answer that comes one frame late shifts the whole run.

    libTAS waits for these answers, then no longer sleeps between two frames. While it records, a fast forward
    skips no picture and no sound.
    """
    script = folder / "pace.lua"
    script.write_text(f"""callback.onFrame(function()
  local frame = movie.currentFrame()
  if frame >= {FRAMES_BEFORE_THE_CLICK} and frame < {FRAMES_BEFORE_THE_CLICK + FRAMES_OF_THE_ANSWERS} then
    runtime.sleepMS({MILLISECONDS_FOR_AN_ANSWER})
  elseif frame == {FRAMES_BEFORE_THE_CLICK + FRAMES_OF_THE_ANSWERS} then
    runtime.setFastForward(1)
  end
end)
""")
    return script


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
    seconds = length_of(run) / FRAMES_PER_SECOND
    picture = ["-c:v", "libx264", "-crf", "18", "-pix_fmt", "yuv420p"]
    sound = ["-c:a", "aac", "-b:a", "192k"]
    reads = ["-sseof", str(-seconds), "-i", str(recorded)]
    return ["ffmpeg", "-v", "error", "-y", *reads, *picture, *sound, "-movflags", "+faststart", str(video)]


def length_of(run: Run) -> int:
    return sum(hold.frames for hold in keys_of(run.levels))


def compared_pictures(video: Path, photographs: Mapping[int, Path], folder: Path) -> Iterator[ComparedPicture]:
    of_the_film = folder / "film"
    of_the_film.mkdir()
    chosen = "+".join(f"eq(n\\,{frame})" for frame in photographs)
    reads = ["ffmpeg", "-v", "error", "-i", str(video), "-vf", f"select={chosen}", "-fps_mode", "passthrough"]
    subprocess.run([*reads, str(of_the_film / "%05d.png")], check=True)
    for (frame, played), filmed in zip(photographs.items(), sorted(of_the_film.iterdir()), strict=True):
        yield frame, Image.open(filmed), Image.open(played)


def compared_frames(frames: int, count: int) -> list[int]:
    """The film starts one frame before the run, so it ends without its last frame."""
    return [min(round(frames * share / count), frames - 1) for share in range(1, count + 1)]


def check_that_the_run_went_well(pictures: Iterable[ComparedPicture]) -> None:
    for frame, filmed, played in pictures:
        if (share := different_points(filmed, played)) > MOST_DIFFERENT_POINTS:
            raise FilmingFailed(f"at frame {frame}, {share:.0%} of the film is not like the real game")


def different_points(filmed: Image.Image, played: Image.Image) -> float:
    """The share of the points whose light is different."""
    light = [np.asarray(picture.convert("L"), dtype=int) for picture in (filmed, played.resize(filmed.size))]
    return float((np.abs(light[0] - light[1]) > SHADES_LOST_BY_THE_COMPRESSION).mean())


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("runs", nargs="+", choices=RUNS)
    for name in parser.parse_args().runs:
        print(make(name))


if __name__ == "__main__":
    main()
