"""The runs that the project keeps."""

import re
import tomllib
from pathlib import Path

from play import RUNS

ROOT = Path(__file__).resolve().parents[1]
WORKFLOW = ROOT / ".github/workflows/ci-cd.yaml"
LOOK_OF_THE_FILMS = "video/look-of-the-films.txt"


def test_each_run_has_its_route():
    assert all(kept.route.exists() for kept in RUNS.values())


def test_the_ci_films_each_run():
    filmed = re.findall(r"- run: (\S+)\n\s+route: (\S+)", WORKFLOW.read_text())

    assert dict(filmed) == {name: str(kept.route.relative_to(ROOT).with_suffix("")) for name, kept in RUNS.items()}


def test_the_ci_makes_a_film_again_only_when_its_run_or_the_look_of_the_films_changes():
    (key,) = re.findall(r"key: film-.*hashFiles\((.*)\) }}", WORKFLOW.read_text())

    assert re.findall(r"'([^']+)'", key) == ["{0}.json", "{0}.ltm", "{0}.txt", LOOK_OF_THE_FILMS]


def test_a_new_look_of_the_films_releases_them():
    settings = tomllib.loads((ROOT / "pyproject.toml").read_text())

    released = settings["tool"]["semantic_release"]["commit_parser_options"]["path_filters"]
    assert released == ["tas/*.ltm", LOOK_OF_THE_FILMS]
    assert (ROOT / LOOK_OF_THE_FILMS).exists()
