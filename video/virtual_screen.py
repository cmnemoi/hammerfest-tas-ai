"""A screen that nobody sees, for the players that need a window."""

import os
import subprocess
from collections.abc import Iterator
from contextlib import contextmanager

SCREEN = "1024x768x24"


@contextmanager
def virtual_screen() -> Iterator[str]:
    """A screen without a window manager, which would change the size of the game."""
    reads, writes = os.pipe()
    screen = subprocess.Popen(
        ["Xvfb", "-displayfd", str(writes), "-screen", "0", SCREEN], pass_fds=[writes], stderr=subprocess.DEVNULL
    )
    os.close(writes)
    try:
        with os.fdopen(reads) as number:
            yield f":{number.readline().strip()}"
    finally:
        screen.terminate()
        screen.wait()
