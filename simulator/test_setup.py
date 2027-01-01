"""What is downloaded to build the simulator."""

import hashlib
import io
import json
import tarfile

import pytest
from setup import WrongDownload, blobs_of, checked, file_in_a_package, obfuscated_names


def package(path, content):
    archive = io.BytesIO()
    with tarfile.open(fileobj=archive, mode="w:gz") as tar:
        entry = tarfile.TarInfo(path)
        entry.size = len(content)
        tar.addfile(entry, io.BytesIO(content))
    return archive.getvalue()


def game_made_of(content):
    blob = {"id": "the-blob", "digest": {"sha2_256": hashlib.sha256(content).hexdigest()}}
    build = {"engine": {"blob": blob}, "patcher": {"blob": blob}, "content": blob, "content_i18n": blob}
    return {"channels": {"active": {"build": build}}}


def test_the_files_of_the_game_are_kept_where_the_loader_asks_for_them():
    files = blobs_of(game_made_of(b"engine"), download=lambda url: b"engine")

    assert files == {"api/v1/blobs/the-blob/raw": b"engine"}


def test_a_game_without_a_translation_has_one_file_less():
    game = game_made_of(b"engine")
    game["channels"]["active"]["build"]["content_i18n"] = None

    assert list(blobs_of(game, download=lambda url: b"engine")) == ["api/v1/blobs/the-blob/raw"]


def test_a_game_that_has_changed_is_refused():
    with pytest.raises(WrongDownload, match="the-blob"):
        blobs_of(game_made_of(b"engine"), download=lambda url: b"another engine")


def test_another_ruffle_than_the_expected_one_is_refused():
    digest = hashlib.sha256(b"ruffle").hexdigest()

    assert checked(b"ruffle", digest, name="ruffle") == b"ruffle"
    with pytest.raises(WrongDownload, match="ruffle"):
        checked(b"another program", digest, name="ruffle")


def test_a_file_is_taken_out_of_its_package():
    assert file_in_a_package(package("package/loader.swf", b"loader"), "package/loader.swf") == b"loader"


@pytest.mark.parametrize("names", [{"GameManager": "x7"}, {"x7": "GameManager"}])
def test_the_names_go_from_the_readable_one_to_the_obfuscated_one(names):
    assert obfuscated_names(json.dumps(names).encode()) == {"GameManager": "x7"}
