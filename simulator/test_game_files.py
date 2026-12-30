"""What the loader of the game asks its server for, with the options of the run."""

import json

import pytest
from game_files import UnknownOption, files_of_the_run, prepare

GAME = {
    "id": "the-game",
    "channels": {
        "active": {
            "build": {
                "display_name": "Hammerfest",
                "modes": {
                    "deluxe": {
                        "is_visible": False,
                        "options": {
                            "nightmare": {"is_visible": False, "is_enabled": False},
                            "boost": {"is_visible": False, "is_enabled": False},
                        },
                    }
                },
            }
        }
    },
}


def run_seen_by_the_loader(files):
    return next(
        json.loads(content)
        for path, content in files.items()
        if path.startswith("api/v1/runs/") and path.endswith(".json")
    )


def test_the_run_has_the_options_that_were_chosen():
    files = files_of_the_run(GAME, ["boost"])

    assert run_seen_by_the_loader(files)["game_options"] == ["boost"]
    assert json.loads(json.loads(files["params.json"])["options"])["options"] == ["boost"]
    assert json.loads(json.loads(files["params.json"])["run"])["game_options"] == ["boost"]


def test_a_run_can_have_no_option():
    assert run_seen_by_the_loader(files_of_the_run(GAME, []))["game_options"] == []


def test_modes_and_options_are_unlocked():
    mode = run_seen_by_the_loader(files_of_the_run(GAME, []))["build"]["modes"]["deluxe"]

    assert mode["is_visible"] and mode["is_enabled"]
    assert mode["options"]["nightmare"] == {"is_visible": True, "is_enabled": True}


def test_an_option_that_the_game_does_not_have_is_refused():
    with pytest.raises(UnknownOption, match="turbo"):
        files_of_the_run(GAME, ["boost", "turbo"])


@pytest.fixture
def downloads(tmp_path):
    folder = tmp_path / "www"
    (folder / "api/v1/blobs/engine").mkdir(parents=True)
    (folder / "api/v1/blobs/engine/raw").write_bytes(b"engine")
    (folder / "assets").mkdir()
    (folder / "assets/loader.swf").write_bytes(b"loader")
    return folder


def test_each_choice_of_options_has_its_folder_and_shares_the_downloads(downloads):
    boost, none = prepare(["boost"], downloads, GAME), prepare([], downloads, GAME)

    assert boost != none
    for folder in (boost, none):
        assert (folder / "api/v1/blobs/engine/raw").read_bytes() == b"engine"
        assert (folder / "assets/loader.swf").read_bytes() == b"loader"
        assert (folder / "params.json").exists()


def test_preparing_twice_gives_the_same_folder_whatever_the_order(downloads):
    assert prepare(["nightmare", "boost"], downloads, GAME) == prepare(["boost", "nightmare"], downloads, GAME)
