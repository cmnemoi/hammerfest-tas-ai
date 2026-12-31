"""The runs that the project keeps."""

import re
from pathlib import Path

from play import RUNS

ROOT = Path(__file__).resolve().parents[1]
WORKFLOW = ROOT / ".github/workflows/ci-cd.yaml"


def test_each_run_has_its_route():
    assert all(kept.route.exists() for kept in RUNS.values())


def test_the_ci_films_each_run():
    filmed = re.findall(r"- run: (\S+)\n\s+route: (\S+)", WORKFLOW.read_text())

    assert dict(filmed) == {name: str(kept.route.relative_to(ROOT).with_suffix("")) for name, kept in RUNS.items()}
