"""The files that the loader of the game asks for, laid out as the Eternalfest server would serve them.

What is downloaded once is in build/www. Each choice of options then has its own folder next to it.
"""

import copy
import json
from collections.abc import Mapping, Sequence
from pathlib import Path

HERE = Path(__file__).resolve().parent
DOWNLOADS = HERE.parent / "build/www"
MODE = "deluxe"
RUN_ID = "11111111-1111-4111-8111-111111111111"
SETTINGS = {"detail": True, "shake": True, "sound": True, "music": False, "volume": 100, "locale": "fr-FR"}
FAMILIES_OF_A_COMPLETE_ACCOUNT = [
    *(0, 1, 2, 3, 4, 10, 11, 12, 19),
    *range(100, 114),
    *range(1000, 1019),
    *(1023, 1025, 1026, 1030),
    *range(5000, 5016),
]

type Files = dict[str, bytes]
"""The content of each file, by its path."""


class UnknownOption(Exception):
    pass


def read_game() -> dict:
    return json.loads((HERE / "game.json").read_text())


def prepare(options: Sequence[str], downloads: Path = DOWNLOADS, game: Mapping | None = None) -> Path:
    """The folder of the files for a run with these options."""
    chosen = sorted(options)
    folder = downloads.with_name("-".join([downloads.name, *(chosen or ["no-option"])]))
    for path, content in files_of_the_run(game or read_game(), chosen).items():
        write(folder / path, content)
    for shared in ("assets", "api/v1/blobs"):
        link = folder / shared
        if not link.exists():
            link.symlink_to(downloads / shared)
    return folder


def files_of_the_run(game: Mapping, options: Sequence[str]) -> Files:
    game = _with_everything_unlocked(game)
    build = game["channels"]["active"]["build"]
    if unknown := set(options) - set(build["modes"][MODE]["options"]):
        raise UnknownOption(", ".join(sorted(unknown)))
    run = {
        "id": RUN_ID,
        "created_at": "2026-10-04T19:33:39.000Z",
        "started_at": None,
        "result": None,
        "game": {"type": "Game", "id": game["id"], "display_name": build["display_name"]},
        "channel": {"type": "GameChannel", "key": "main"},
        "build": build,
        "user": {"type": "User", "id": "00000000-0000-0000-0000-000000000000", "display_name": "Igor"},
        "game_mode": MODE,
        "game_options": list(options),
        "settings": SETTINGS,
    }
    start = {
        "run": {"id": RUN_ID},
        "key": RUN_ID,
        "families": ",".join(map(str, FAMILIES_OF_A_COMPLETE_ACCOUNT)),
        "items": {},
    }
    choices = {"mode": MODE, "options": list(options), "settings": SETTINGS, "locale": SETTINGS["locale"]}
    parameters = {
        "object_id": "swf1234",
        "run": _compact(run),
        "game": game["id"],
        "options": _compact(choices),
    }
    return {
        f"api/v1/runs/{RUN_ID}.json": json.dumps(run).encode(),
        f"api/v1/runs/{RUN_ID}/start": json.dumps(start).encode(),
        f"api/v1/games/{game['id']}": json.dumps(game).encode(),
        "params.json": json.dumps(parameters).encode(),
    }


def write(path: Path, content: bytes) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(content)


def _with_everything_unlocked(game: Mapping) -> dict:
    """The loader refuses the modes and the options that the player has not unlocked yet."""
    game = copy.deepcopy(dict(game))
    for mode in game["channels"]["active"]["build"]["modes"].values():
        for lock in (mode, *mode["options"].values()):
            lock.update(is_visible=True, is_enabled=True)
    return game


def _compact(content: Mapping) -> str:
    return json.dumps(content, separators=(",", ":"))
