import subprocess
from datetime import UTC, datetime
from pathlib import Path

import pytest
from released_films import (
    Length,
    ReleasedFilm,
    creation_of,
    described,
    length_of,
    name_the_files_after_the_release,
    table_of,
)

ROOT = Path(__file__).resolve().parents[1]
ON_A_WINTER_MORNING = datetime(2027, 1, 2, 10, 20, 28, tzinfo=UTC)
ON_A_SUMMER_EVENING = datetime(2027, 7, 14, 22, 5, tzinfo=UTC)


@pytest.mark.parametrize(
    ("pictures", "text"),
    [(972, "24.3 s"), (2846, "1 min 11.2 s"), (36833, "15 min 20.8 s"), (2399, "1 min 0.0 s"), (2400, "1 min 0.0 s")],
)
def test_a_length_is_written_in_minutes_and_seconds(pictures, text):
    assert described(Length(pictures=pictures, pictures_per_second=40)) == text


def test_the_table_gives_the_length_and_the_creation_of_each_film():
    films = [
        ReleasedFilm("speedrun", Length(pictures=36833, pictures_per_second=40), ON_A_WINTER_MORNING),
        ReleasedFilm("order_15.11.1", Length(pictures=972, pictures_per_second=40), ON_A_SUMMER_EVENING),
    ]

    assert table_of(films).splitlines() == [
        "| Run | Length of the film | Pictures | Created (Paris time) |",
        "|---|---:|---:|---|",
        "| `speedrun` | 15 min 20.8 s | 36,833 | 2027-01-02 11:20 |",
        "| `order_15.11.1` | 24.3 s | 972 | 2027-07-15 00:05 |",
    ]


def test_the_files_of_a_run_take_the_version_and_the_time_of_its_creation(tmp_path):
    for name in ("speedrun.mp4", "speedrun.ltm", "speedrun.txt", "speedrun_rng.mp4", "order_15.11.1.mp4"):
        (tmp_path / name).write_text(name)
    creations = {
        "speedrun": ON_A_WINTER_MORNING,
        "speedrun_rng": ON_A_SUMMER_EVENING,
        "order_15.11.1": ON_A_SUMMER_EVENING,
    }

    name_the_files_after_the_release(tmp_path, tag="v0.15.0", creations=creations)

    assert {file.name: file.read_text() for file in tmp_path.iterdir()} == {
        "speedrun_v0.15.0_2027-01-02_11h20.mp4": "speedrun.mp4",
        "speedrun_v0.15.0_2027-01-02_11h20.ltm": "speedrun.ltm",
        "speedrun_v0.15.0_2027-01-02_11h20.txt": "speedrun.txt",
        "speedrun_rng_v0.15.0_2027-07-15_00h05.mp4": "speedrun_rng.mp4",
        "order_15.11.1_v0.15.0_2027-07-15_00h05.mp4": "order_15.11.1.mp4",
    }


def test_the_length_is_read_in_the_film(tmp_path):
    film = tmp_path / "film.mp4"
    black = ["-f", "lavfi", "-i", "color=black:size=16x16:rate=40", "-frames:v", "50"]
    subprocess.run(["ffmpeg", "-v", "error", *black, str(film)], check=True)

    assert length_of(film) == Length(pictures=50, pictures_per_second=40)


def test_a_run_is_created_when_its_libtas_movie_last_changes(tmp_path):
    movie, other_file = tmp_path / "route.ltm", tmp_path / "other"
    _git(tmp_path, "init", "--quiet")
    for file, content, date in [
        (movie, "slow", "2027-01-01T08:00:00+00:00"),
        (movie, "quick", "2027-01-02T10:20:28+00:00"),
        (other_file, "", "2027-01-03T08:00:00+00:00"),
    ]:
        file.write_text(content)
        _git(tmp_path, "add", ".")
        _git(tmp_path, "commit", "--quiet", "--no-verify", "--message", content or "other", "--date", date)

    assert creation_of(movie) == ON_A_WINTER_MORNING


def test_a_movie_that_git_does_not_know_has_no_creation(tmp_path):
    _git(tmp_path, "init", "--quiet")
    (tmp_path / "other").touch()
    _git(tmp_path, "add", ".")
    _git(tmp_path, "commit", "--quiet", "--no-verify", "--message", "other")

    with pytest.raises(ValueError, match="route.ltm"):
        creation_of(tmp_path / "route.ltm")


def test_the_notes_of_the_release_show_the_table():
    workflow = (ROOT / ".github/workflows/ci-cd.yaml").read_text()
    notes = (ROOT / "release/.release_notes.md.j2").read_text()

    assert "released_films.py describe build/films release/.films.md" in workflow
    assert '{% include ".films.md" %}' in notes


def _git(folder, *arguments):
    someone = ["-c", "user.name=someone", "-c", "user.email=someone@example.com", "-c", "commit.gpgsign=false"]
    subprocess.run(["git", "-C", str(folder), *someone, *arguments], check=True)
