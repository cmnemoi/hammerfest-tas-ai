"""The files that the loader of the game asks for, laid out as the Eternalfest server would serve them.

What is downloaded once is in build/www. Each choice of options then has its own folder next to it.
"""

import copy
import json
from collections.abc import Mapping, Sequence
from dataclasses import dataclass
from pathlib import Path

HERE = Path(__file__).resolve().parent
DOWNLOADS = HERE.parent / "build/www"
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


@dataclass(frozen=True)
class Contree:
    """A game of Eternalfest, and how it is played here."""

    name: str
    mode: str
    families: tuple[int, ...]
    """The items that the player has unlocked."""
    game: Mapping
    """What the Eternalfest server says about the game."""


def _read_game(name: str) -> dict:
    return json.loads((HERE / f"games/{name}.json").read_text())


HAMMERFEST_DELUXE = Contree(
    name="hammerfest-deluxe",
    mode="deluxe",
    families=tuple(FAMILIES_OF_A_COMPLETE_ACCOUNT),
    game=_read_game("hammerfest-deluxe"),
)


def _families_given_by(game: Mapping) -> tuple[int, ...]:
    return tuple(map(int, game["channels"]["active"]["build"]["families"].split(",")))


_LES_DERNIERS_ORDRES = _read_game("derniers-ordres")
DERNIERS_ORDRES = Contree(
    name="derniers-ordres", mode="solo", families=_families_given_by(_LES_DERNIERS_ORDRES), game=_LES_DERNIERS_ORDRES
)

_LE_CENOTAPHE_DE_BYAKUREN = _read_game("cenotaphe-de-byakuren")
CENOTAPHE_DE_BYAKUREN = Contree(
    name="cenotaphe-de-byakuren",
    mode="solo",
    families=_families_given_by(_LE_CENOTAPHE_DE_BYAKUREN),
    game=_LE_CENOTAPHE_DE_BYAKUREN,
)

_LA_GROTTE_DES_HEROS = _read_game("grotte-des-heros")
GROTTE_DES_HEROS = Contree(
    name="grotte-des-heros", mode="solo", families=_families_given_by(_LA_GROTTE_DES_HEROS), game=_LA_GROTTE_DES_HEROS
)

_LA_CITADELLE_DU_JUGEMENT = _read_game("citadelle-du-jugement")
CITADELLE_DU_JUGEMENT = Contree(
    name="citadelle-du-jugement",
    mode="solo",
    families=_families_given_by(_LA_CITADELLE_DU_JUGEMENT),
    game=_LA_CITADELLE_DU_JUGEMENT,
)

CONTREES = (HAMMERFEST_DELUXE, DERNIERS_ORDRES, CENOTAPHE_DE_BYAKUREN, GROTTE_DES_HEROS, CITADELLE_DU_JUGEMENT)


def prepare(options: Sequence[str], contree: Contree = HAMMERFEST_DELUXE, downloads: Path = DOWNLOADS) -> Path:
    """The folder of the files for a run of the contree with these options."""
    chosen = sorted(options)
    folder = downloads.with_name("-".join([downloads.name, contree.name, *(chosen or ["no-option"])]))
    for path, content in files_of_the_run(contree, chosen).items():
        write(folder / path, content)
    for shared in ("assets", "api/v1/blobs"):
        link = folder / shared
        if not link.exists():
            link.symlink_to(downloads / shared)
    return folder


def files_of_the_run(contree: Contree, options: Sequence[str]) -> Files:
    game = _with_everything_unlocked(contree.game)
    build = game["channels"]["active"]["build"]
    if unknown := set(options) - set(build["modes"][contree.mode]["options"]):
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
        "game_mode": contree.mode,
        "game_options": list(options),
        "settings": SETTINGS,
    }
    start = {
        "run": {"id": RUN_ID},
        "key": RUN_ID,
        "families": ",".join(map(str, contree.families)),
        "items": {},
    }
    choices = {"mode": contree.mode, "options": list(options), "settings": SETTINGS, "locale": SETTINGS["locale"]}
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
    if path.exists() and path.read_bytes() == content:
        return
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
