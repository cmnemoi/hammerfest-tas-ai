"""The Flash Player of Adobe, and the library that drives it. They come in build/ when something first needs them.

Nothing else needs them, so setup.py leaves them out: Adobe no longer supports its player, and may stop to serve it.
"""

import subprocess
from pathlib import Path

from game_files import write
from setup import BUILD, HERE, checked, download, file_in_a_package

FLASH_PLAYER = BUILD / "flash-player/flashplayer"
"""The last one for Linux, 32.0.0.465. The driver knows the addresses of its code, so no other version can do."""
FLASH_ARCHIVE = "https://fpdownload.macromedia.com/pub/flashplayer/updaters/32/flash_player_sa_linux.x86_64.tar.gz"
DIGEST_OF_FLASH = "883f7aa23301fc80de879501157533a4acdbfee0721ed7c57676dc032fdf96c3"
DRIVER = FLASH_PLAYER.with_name("driver.so")
SOURCE_OF_THE_DRIVER = HERE / "flash/driver.c"


def get_flash_player() -> None:
    if not FLASH_PLAYER.exists():
        archive = checked(download(FLASH_ARCHIVE), DIGEST_OF_FLASH, name=FLASH_ARCHIVE)
        write(FLASH_PLAYER, file_in_a_package(archive, "flashplayer"))
        FLASH_PLAYER.chmod(0o755)
    if not is_up_to_date(DRIVER, SOURCE_OF_THE_DRIVER):
        build_driver()


def is_up_to_date(built: Path, source: Path) -> bool:
    return built.exists() and built.stat().st_mtime >= source.stat().st_mtime


def build_driver() -> None:
    options = ["-shared", "-fPIC", "-O1", "-Wall", "-Wextra"]
    subprocess.run(["cc", *options, "-o", str(DRIVER), str(SOURCE_OF_THE_DRIVER), "-ldl"], check=True)
