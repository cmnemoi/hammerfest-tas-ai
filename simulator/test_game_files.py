"""What the loader of the game asks its server for, with the options of the run."""

import json
from dataclasses import replace

import pytest
from game_files import (
    CENOTAPHE_DE_BYAKUREN,
    DERNIERS_ORDRES,
    HAMMERFEST_DELUXE,
    Contree,
    UnknownOption,
    files_of_the_run,
    prepare,
)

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
CONTREE = Contree("hammerfest", mode="deluxe", families=(0, 7), game=GAME)


def run_seen_by_the_loader(files):
    return next(
        json.loads(content)
        for path, content in files.items()
        if path.startswith("api/v1/runs/") and path.endswith(".json")
    )


def test_the_run_has_the_options_that_were_chosen():
    files = files_of_the_run(CONTREE, ["boost"])

    assert run_seen_by_the_loader(files)["game_options"] == ["boost"]
    assert json.loads(json.loads(files["params.json"])["options"])["options"] == ["boost"]
    assert json.loads(json.loads(files["params.json"])["run"])["game_options"] == ["boost"]


def test_a_run_can_have_no_option():
    assert run_seen_by_the_loader(files_of_the_run(CONTREE, []))["game_options"] == []


def test_the_game_shows_every_detail_by_default():
    settings = run_seen_by_the_loader(files_of_the_run(CONTREE, []))["settings"]
    assert settings["detail"] is True
    assert settings["shake"] is True


def test_a_game_in_low_detail_neither_shows_details_nor_shakes():
    settings = run_seen_by_the_loader(files_of_the_run(CONTREE, [], in_low_detail=True))["settings"]
    assert settings["detail"] is False
    assert settings["shake"] is False


def test_modes_and_options_are_unlocked():
    mode = run_seen_by_the_loader(files_of_the_run(CONTREE, []))["build"]["modes"]["deluxe"]

    assert mode["is_visible"] and mode["is_enabled"]
    assert mode["options"]["nightmare"] == {"is_visible": True, "is_enabled": True}


def test_an_option_that_the_game_does_not_have_is_refused():
    with pytest.raises(UnknownOption, match="turbo"):
        files_of_the_run(CONTREE, ["boost", "turbo"])


@pytest.fixture
def downloads(tmp_path):
    folder = tmp_path / "www"
    (folder / "api/v1/blobs/engine").mkdir(parents=True)
    (folder / "api/v1/blobs/engine/raw").write_bytes(b"engine")
    (folder / "assets").mkdir()
    (folder / "assets/loader.swf").write_bytes(b"loader")
    return folder


def test_each_choice_of_options_has_its_folder_and_shares_the_downloads(downloads):
    boost, none = prepare(["boost"], CONTREE, downloads), prepare([], CONTREE, downloads)

    assert boost != none
    for folder in (boost, none):
        assert (folder / "api/v1/blobs/engine/raw").read_bytes() == b"engine"
        assert (folder / "assets/loader.swf").read_bytes() == b"loader"
        assert (folder / "params.json").exists()


def test_preparing_twice_gives_the_same_folder_whatever_the_order(downloads):
    assert prepare(["nightmare", "boost"], CONTREE, downloads) == prepare(["boost", "nightmare"], CONTREE, downloads)


def test_each_contree_has_its_folder_even_with_the_same_options(downloads):
    another = replace(CONTREE, name="another")

    assert prepare(["boost"], CONTREE, downloads) != prepare(["boost"], another, downloads)


def start_seen_by_the_loader(files):
    return next(json.loads(content) for path, content in files.items() if path.endswith("/start"))


def test_a_game_in_low_detail_has_its_own_folder(downloads):
    assert prepare([], CONTREE, downloads, in_low_detail=True) != prepare([], CONTREE, downloads)


def test_the_player_owns_the_families_of_the_contree():
    assert start_seen_by_the_loader(files_of_the_run(CONTREE, []))["families"] == "0,7"


@pytest.mark.parametrize("contree", [HAMMERFEST_DELUXE, DERNIERS_ORDRES], ids=lambda contree: contree.name)
def test_the_contrees_of_the_repository_can_be_played_with_nightmare_and_boost(contree):
    run = run_seen_by_the_loader(files_of_the_run(contree, ["nightmare", "boost"]))

    assert run["game"]["display_name"] == contree.game["channels"]["active"]["build"]["display_name"]
    assert run["game_mode"] in run["build"]["modes"]


def test_the_cenotaph_can_be_played_by_someone_who_owns_the_black_lamp():
    run = run_seen_by_the_loader(files_of_the_run(CENOTAPHE_DE_BYAKUREN, []))

    assert run["game"]["display_name"] == "Le Cénotaphe de Byakuren"
    assert run["game_mode"] in run["build"]["modes"]


def test_a_game_can_read_its_files_while_another_one_prepares_the_same(downloads):
    folder = prepare(["boost"], downloads=downloads)
    parameters = folder / "params.json"
    written_at = parameters.stat().st_mtime_ns

    prepare(["boost"], downloads=downloads)

    assert parameters.stat().st_mtime_ns == written_at
