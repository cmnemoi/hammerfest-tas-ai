"""Builds the simulator in build/: a patched Ruffle, and the files of each contrée of Eternalfest that it loads.

Usage: setup.py [--keep-simulator]
"""

import argparse
import hashlib
import io
import json
import shutil
import subprocess
import tarfile
import urllib.request
from collections.abc import Callable, Mapping
from pathlib import Path

from game_files import CONTREES, DOWNLOADS, Files, write

HERE = Path(__file__).resolve().parent
BUILD = HERE.parent / "build"
RUFFLE = BUILD / "ruffle"
SIMULATOR = BUILD / "tasprobe"
RUFFLE_REPOSITORY = "https://github.com/ruffle-rs/ruffle"
RUFFLE_VERSION = "v0.8.0"
RUFFLE_WITH_A_WINDOW = BUILD / "with-a-window/ruffle"
"""The official program, which libTAS plays and films. The simulator has no window."""
RUFFLE_ARCHIVE = f"{RUFFLE_REPOSITORY}/releases/download/{RUFFLE_VERSION}/ruffle-0.8.0-linux-x86_64.tar.gz"
DIGEST_OF_RUFFLE = "3b11e856b7676fd95ec96175e252675b9a0dfdf9fe4de802f5a4196a399bfb79"
BLOBS = "https://eternalfest.net/api/v1/blobs"
PACKAGES = "https://npm.eternal-twin.net/@{name}/-/{file}-{version}.tgz"
VERSION_OF_THE_NAMES = "0.5.0"
VERSION_OF_THE_LOADER = "5.1.1"
"""It plays every contrée, even those that came out with an older one: the loader 4.1.0 cannot start here."""


class WrongDownload(Exception):
    pass


def download(url: str) -> bytes:
    with urllib.request.urlopen(url) as answer:
        return answer.read()


def set_up(*, keep_simulator: bool) -> None:
    for contree in CONTREES:
        for path, content in blobs_of(contree.game, download).items():
            write(DOWNLOADS / path, content)
    write(DOWNLOADS / "assets/loader.swf", download_loader())
    write(BUILD / "map.json", json.dumps(download_names()).encode())
    if not (keep_simulator and SIMULATOR.exists()):
        build_ruffle()
    download_ruffle_with_a_window()


def blobs_of(game: Mapping, download: Callable[[str], bytes]) -> Files:
    """The files that Eternalfest keeps, exactly those described in simulator/games. Some contrées have no translation."""
    build = game["channels"]["active"]["build"]
    blobs = (build["engine"]["blob"], build["patcher"]["blob"], build["content"], build["content_i18n"])
    files = {}
    for blob in filter(None, blobs):
        content = download(f"{BLOBS}/{blob['id']}/raw")
        files[f"api/v1/blobs/{blob['id']}/raw"] = checked(content, blob["digest"]["sha2_256"], name=blob["id"])
    return files


def checked(content: bytes, digest: str, *, name: str) -> bytes:
    if hashlib.sha256(content).hexdigest() != digest:
        raise WrongDownload(f"{name} is not the expected file: its content has changed")
    return content


def download_loader() -> bytes:
    package = download(PACKAGES.format(name="eternalfest/loader", file="loader", version=VERSION_OF_THE_LOADER))
    return file_in_a_package(package, "package/build/lib/loader.flash8.swf")


def download_names() -> dict[str, str]:
    package = download(PACKAGES.format(name="eternalfest-types/game", file="game", version=VERSION_OF_THE_NAMES))
    return obfuscated_names(file_in_a_package(package, "package/hf.map.json"))


def obfuscated_names(names_in_the_package: bytes) -> dict[str, str]:
    """The name in the game of each readable name. Some versions of the package give the opposite."""
    names = json.loads(names_in_the_package)
    if "GameManager" in names:
        return names
    return {readable: obfuscated for obfuscated, readable in names.items()}


def file_in_a_package(package: bytes, path: str) -> bytes:
    with tarfile.open(fileobj=io.BytesIO(package)) as tar:
        file = tar.extractfile(path)
        if file is None:
            raise WrongDownload(f"{path} is not a file of the package")
        return file.read()


def download_ruffle_with_a_window() -> None:
    archive = checked(download(RUFFLE_ARCHIVE), DIGEST_OF_RUFFLE, name=RUFFLE_ARCHIVE)
    write(RUFFLE_WITH_A_WINDOW, file_in_a_package(archive, "ruffle"))
    RUFFLE_WITH_A_WINDOW.chmod(0o755)


def build_ruffle() -> None:
    if not RUFFLE.exists():
        clone = ["git", "clone", "-q", "--depth", "1", "-b", RUFFLE_VERSION, RUFFLE_REPOSITORY, str(RUFFLE)]
        subprocess.run(clone, check=True)
        subprocess.run(["git", "apply", str(HERE / "ruffle-core.patch")], cwd=RUFFLE, check=True)
        manifest = RUFFLE / "Cargo.toml"
        manifest.write_text(manifest.read_text().replace("members = [\n", 'members = [\n    "tasprobe",\n', 1))
    shutil.copytree(HERE / "harness", RUFFLE / "tasprobe", dirs_exist_ok=True)
    subprocess.run(["cargo", "build", "--release", "-p", "tasprobe"], cwd=RUFFLE, check=True)
    shutil.copy2(RUFFLE / "target/release/tasprobe", SIMULATOR)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--keep-simulator", action="store_true", help="do not build it again if it is already there")
    set_up(keep_simulator=parser.parse_args().keep_simulator)
    print("Simulator ready:", SIMULATOR)
