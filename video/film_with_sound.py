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
from contextlib import contextmanager, suppress
from datetime import UTC, datetime, timedelta
from functools import partial
from pathlib import Path

import numpy as np
from accelerated_wait import Wait, filters_that_show, is_a_wait_of_days, waits_of
from convert_inputs import write_inputs
from film_run import FilmingFailed
from game_files import RUN_ID, Contree, prepare
from hftas.ruffle import Launch, libtas_command
from libtas_movie import (
    FRAMES_BEFORE_THE_CLICK,
    FRAMES_PER_SECOND,
    clock_at_the_launch,
    frames_of,
    movie_of,
    ticks_of_the_keys,
    write_movie,
)
from PIL import Image
from play import RUNS
from real_game import MILLISECONDS_PER_FRAME, MILLISECONDS_PER_SECOND
from run import Run, frames_until_the_last_exit, read_run
from setup import RUFFLE_WITH_A_WINDOW

BUILD = Path(__file__).resolve().parents[1] / "build"
SCREEN = "1024x768x24"
LONGEST_ERROR = 3000
SECONDS_TO_LAUNCH = 300
SECONDS_BETWEEN_TWO_LOOKS = 0.1
SECONDS_TO_CLOSE = 20
END_OF_THE_MOVIE = "end-of-the-movie"
MOST_SECONDS_PER_SECOND_OF_THE_RUN = 4
FRAMES_OF_THE_ANSWERS = 40
MILLISECONDS_FOR_AN_ANSWER = 50
ONE_PICTURE_PER_FRAME = 0
"""How libTAS writes that a frame is one picture of the film, however long it lasts."""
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
        shown = chosen_among(pictures_of_the_film(run), COMPARED_PICTURES)
        photographs = {frame: Path(folder) / f"{frame:05}.png" for frame in shown}
        prepare(run.options, kept.contree)  # Now, or the two games would both write the same files.
        with ThreadPoolExecutor() as beside_the_recording:
            text = beside_the_recording.submit(write_inputs, kept, photographs)
            recorded = record_despite_a_crash(partial(record, run, movie, kept.contree), Path(folder))
            subprocess.run(mp4_without_the_menu(recorded, run, encoded), check=True)
        written = text.result()
        check_that_the_run_went_well(compared_pictures(encoded, shown, photographs, Path(folder)))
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
    settings_of_libtas(folder, run)
    files = prepare(run.options, contree)
    clock = datetime(1970, 1, 1, tzinfo=UTC) + timedelta(microseconds=clock_at_the_launch(run))
    with served(files) as url, virtual_screen() as display:
        launch = Launch(url, json.loads((files / f"api/v1/runs/{RUN_ID}.json").read_text()), clock_start=clock)
        libtas, *game = libtas_command("libTAS", str(RUFFLE_WITH_A_WINDOW), launch, encode=True)
        command = [libtas, "--non-interactive", "--read", str(movie), "--dump", str(folder / "part.mkv")]
        command += ["--lua", str(script_of_the_pace(folder, frames=len(frames_of(run)))), *game]
        play_to_the_end(
            command,
            environment_of_libtas(folder, display),
            log=folder / "log",
            seconds=longest_recording(seconds_recorded(run)),
            end_of_the_movie=folder / END_OF_THE_MOVIE,
        )
    return longest_part(folder)


def longest_recording(seconds: float) -> float:
    return SECONDS_TO_LAUNCH + MOST_SECONDS_PER_SECOND_OF_THE_RUN * seconds


def play_to_the_end(
    command: list[str], environment: Mapping[str, str], *, log: Path, seconds: float, end_of_the_movie: Path
) -> None:
    """When the game cannot start, libTAS waits for it forever. When it ends well, ffmpeg still writes the recording.

    A game that had long frames never closes after its movie: its sound waits for a clock that has stopped. We then stop it.
    """
    deadline = time.monotonic() + seconds
    with log.open("w") as output:
        libtas = subprocess.Popen(
            command, env=environment, stdout=output, stderr=subprocess.STDOUT, start_new_session=True
        )
        try:
            if closes_after_its_movie(libtas, deadline, end_of_the_movie):
                failed = libtas.wait(timeout=max(0, deadline - time.monotonic())) != 0
            else:
                stop_after_the_movie(libtas, deadline)
                failed = False
            wait_for_the_programs_of(libtas.pid, deadline)
        except TimeoutError, subprocess.TimeoutExpired:
            os.killpg(libtas.pid, signal.SIGKILL)
            libtas.wait()
            failed = True
    if failed:
        raise RecordingCrashed(log.read_text(errors="replace")[-LONGEST_ERROR:])


def closes_after_its_movie(libtas: subprocess.Popen[bytes], deadline: float, end_of_the_movie: Path) -> bool:
    while libtas.poll() is None and time.monotonic() < deadline:
        if end_of_the_movie.exists() and time.time() - end_of_the_movie.stat().st_mtime > SECONDS_TO_CLOSE:
            return False
        time.sleep(SECONDS_BETWEEN_TWO_LOOKS)
    return True


def stop_after_the_movie(libtas: subprocess.Popen[bytes], deadline: float) -> None:
    """The game first: ffmpeg then ends the recording. libTAS stays open once it has lost its game."""
    for number, program in programs_of(libtas.pid).items():
        if program == RUFFLE_WITH_A_WINDOW.resolve():
            os.kill(number, signal.SIGKILL)
    while programs_of(libtas.pid).keys() - {libtas.pid}:
        if time.monotonic() > deadline:
            raise TimeoutError
        time.sleep(SECONDS_BETWEEN_TWO_LOOKS)
    libtas.kill()
    libtas.wait()


def programs_of(session: int) -> dict[int, Path]:
    """The file of each program that still runs, by the number of its process."""
    programs = {}
    for process in Path("/proc").glob("[0-9]*"):
        with suppress(OSError):  # This one has just ended, or is not ours.
            if os.getsid(int(process.name)) == session:
                programs[int(process.name)] = (process / "exe").readlink()
    return programs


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


def settings_of_libtas(home: Path, run: Run) -> None:
    pictures_per_second = ONE_PICTURE_PER_FRAME if waits_for_days(run) else FRAMES_PER_SECOND
    folder = home / ".config/libTAS"
    folder.mkdir(parents=True)
    (folder / "libTAS.ini").write_text("[General]\nallow_downloads=0\n")
    (folder / f"{RUFFLE_WITH_A_WINDOW.name}.ini").write_text(f"[shared]\nvideo_framerate={pictures_per_second}\n")


def script_of_the_pace(folder: Path, *, frames: int) -> Path:
    """The server answers by the clock on the wall: an answer that comes one frame late shifts the whole run.

    libTAS waits for these answers, then no longer sleeps between two frames. While it records, a fast forward
    skips no picture and no sound. The script also tells when the last frame comes.
    """
    script = folder / "pace.lua"
    script.write_text(f"""callback.onFrame(function()
  local frame = movie.currentFrame()
  if frame >= {FRAMES_BEFORE_THE_CLICK} and frame < {FRAMES_BEFORE_THE_CLICK + FRAMES_OF_THE_ANSWERS} then
    runtime.sleepMS({MILLISECONDS_FOR_AN_ANSWER})
  elseif frame == {FRAMES_BEFORE_THE_CLICK + FRAMES_OF_THE_ANSWERS} then
    runtime.setFastForward(1)
  end
  if frame >= {frames} then
    io.open("{folder / END_OF_THE_MOVIE}", "w"):close()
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
    picture = ["-c:v", "libx264", "-crf", "18", "-pix_fmt", "yuv420p"]
    sound = ["-c:a", "aac", "-b:a", "192k"]
    reads = [
        "-sseof",
        str(-seconds_recorded(run)),
        "-i",
        str(recorded),
        *filters_that_show(waits_of_the_run(run), recorded.parent),
    ]
    return ["ffmpeg", "-v", "error", "-y", *reads, *picture, *sound, "-movflags", "+faststart", str(video)]


def seconds_recorded(run: Run) -> float:
    return sum(milliseconds_recorded(run)) / MILLISECONDS_PER_SECOND


def milliseconds_recorded(run: Run) -> list[int]:
    """How long the recording of libTAS shows each frame of the movie."""
    lengths = [tick.milliseconds for tick in ticks_of_the_keys(run)]
    if not waits_for_days(run):
        return lengths
    for length in lengths:
        if length != MILLISECONDS_PER_FRAME and not is_a_wait_of_days(length):
            raise FilmingFailed(f"the film of a run that waits for days cannot show a frame of {length} ms")
    return [MILLISECONDS_PER_FRAME] * len(lengths)


def waits_for_days(run: Run) -> bool:
    return bool(waits_of_the_run(run))


def waits_of_the_run(run: Run) -> list[Wait]:
    return waits_of([tick.milliseconds for tick in ticks_of_the_keys(run)])


def pictures_of_the_film(run: Run) -> dict[int, int]:
    """The picture of the film that shows each frame of the game, except the last two.

    The film starts one frame before the run, and the recording sometimes misses its last picture. The film never shows the frames that Ruffle plays at once with the next one.
    Nothing counts after the last exit: when a contrée ends, the loader of Eternalfest comes back, at the speed of its downloads.
    """
    last_exit = frames_until_the_last_exit(run.levels)
    shown, frame, milliseconds, added_pictures = {}, 0, 0, 0
    added_at = {wait.picture: wait.added_pictures for wait in waits_of_the_run(run)}
    recorded = zip(ticks_of_the_keys(run), milliseconds_recorded(run), strict=True)
    for number, (tick, length) in enumerate(list(recorded)[:-2]):
        frame += tick.frames_of_the_game
        milliseconds += length
        added_pictures += added_at.get(number, 0)
        if frame > last_exit:
            break
        shown[frame] = milliseconds * FRAMES_PER_SECOND // MILLISECONDS_PER_SECOND + added_pictures
    return shown


def compared_pictures(
    video: Path, shown: Mapping[int, int], photographs: Mapping[int, Path], folder: Path
) -> Iterator[ComparedPicture]:
    of_the_film = folder / "film"
    of_the_film.mkdir()
    chosen = "+".join(f"eq(n\\,{picture})" for picture in shown.values())
    reads = ["ffmpeg", "-v", "error", "-i", str(video), "-vf", f"select={chosen}", "-fps_mode", "passthrough"]
    subprocess.run([*reads, str(of_the_film / "%05d.png")], check=True)
    for (frame, played), filmed in zip(photographs.items(), sorted(of_the_film.iterdir()), strict=True):
        yield frame, Image.open(filmed), Image.open(played)


def chosen_among(shown: Mapping[int, int], count: int) -> dict[int, int]:
    """Some frames at regular distances, up to the last one."""
    frames = list(shown)
    chosen = [frames[round(len(frames) * share / count) - 1] for share in range(1, count + 1)]
    return {frame: shown[frame] for frame in chosen}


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
