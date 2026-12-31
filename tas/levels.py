"""The levels of the game, in the files of Eternalfest."""

from pathlib import Path

LEVELS = Path(__file__).resolve().parents[1] / "hammerfest-tas/games/hammerfest-deluxe/src/levels/adventure"


def level_file(level: int) -> Path:
    return LEVELS / f"level{level:03}.lvl"


def gives_items(level: int) -> bool:
    """Levels 30, 40, 50… have no place for the letters of CRYSTAL and the other items."""
    return "<effet " in level_file(level).read_text(encoding="utf-8")
