"""Describes the films of a release, and names their files.

`describe` writes a table with the length of each film and the day its run was created, for the notes of the release.
`rename` adds the version and the creation of the run to the name of each file.
It needs the whole history of git, and ffprobe to describe.

Usage: released_films.py describe FOLDER TABLE.md
       released_films.py rename FOLDER TAG
"""

import argparse
import json
import subprocess
from collections.abc import Iterable, Mapping
from dataclasses import dataclass
from datetime import datetime
from fractions import Fraction
from pathlib import Path
from zoneinfo import ZoneInfo

from play import RUNS

TIME_OF_THE_PLAYERS = ZoneInfo("Europe/Paris")
"""Hammerfest is a French game."""
TENTHS_PER_MINUTE = 600


@dataclass(frozen=True)
class Length:
    pictures: int
    pictures_per_second: Fraction | int


@dataclass(frozen=True)
class ReleasedFilm:
    run: str
    length: Length
    created: datetime


def described(length: Length) -> str:
    tenths = round(length.pictures * 10 / length.pictures_per_second)
    minutes, tenths_left = divmod(tenths, TENTHS_PER_MINUTE)
    seconds = f"{tenths_left / 10:.1f} s"
    return f"{minutes} min {seconds}" if minutes else seconds


def table_of(films: Iterable[ReleasedFilm]) -> str:
    rows = [
        f"| `{film.run}` | {described(film.length)} | {film.length.pictures:,}"
        f" | {film.created.astimezone(TIME_OF_THE_PLAYERS):%Y-%m-%d %H:%M} |"
        for film in films
    ]
    titles = ["| Run | Length of the film | Pictures | Created (Paris time) |", "|---|---:|---:|---|"]
    return "\n".join([*titles, *rows]) + "\n"


def name_the_files_after_the_release(folder: Path, *, tag: str, creations: Mapping[str, datetime]) -> None:
    for file in sorted(folder.iterdir()):
        created = creations[file.stem].astimezone(TIME_OF_THE_PLAYERS)
        file.rename(file.with_name(f"{file.stem}_{tag}_{created:%Y-%m-%d_%Hh%M}{file.suffix}"))


def length_of(film: Path) -> Length:
    asked = ["-select_streams", "v:0", "-show_entries", "stream=nb_frames,avg_frame_rate", "-of", "json"]
    answer = subprocess.run(["ffprobe", "-v", "error", *asked, str(film)], check=True, capture_output=True)
    (pictures,) = json.loads(answer.stdout)["streams"]
    return Length(int(pictures["nb_frames"]), Fraction(pictures["avg_frame_rate"]))


def creation_of(movie: Path) -> datetime:
    """A release comes from a change of a libTAS movie. The date of the author stays the same after a rebase."""
    last_change = ["git", "-C", str(movie.parent), "log", "-1", "--format=%aI", "--", movie.name]
    date = subprocess.run(last_change, check=True, capture_output=True, text=True).stdout.strip()
    if not date:
        raise ValueError(f"git does not know {movie.name}")
    return datetime.fromisoformat(date)


def creations_of_the_runs() -> dict[str, datetime]:
    return {name: creation_of(kept.route.with_suffix(".ltm")) for name, kept in RUNS.items()}


def describe(folder: Path, table: Path) -> None:
    creations = creations_of_the_runs()
    films = [ReleasedFilm(name, length_of(folder / f"{name}.mp4"), created) for name, created in creations.items()]
    table.write_text(table_of(films))


def main() -> None:
    parser = argparse.ArgumentParser()
    actions = parser.add_subparsers(dest="action", required=True)
    describing = actions.add_parser("describe")
    describing.add_argument("folder", type=Path)
    describing.add_argument("table", type=Path)
    renaming = actions.add_parser("rename")
    renaming.add_argument("folder", type=Path)
    renaming.add_argument("tag")
    chosen = parser.parse_args()
    if chosen.action == "describe":
        describe(chosen.folder, chosen.table)
    else:
        name_the_files_after_the_release(chosen.folder, tag=chosen.tag, creations=creations_of_the_runs())


if __name__ == "__main__":
    main()
