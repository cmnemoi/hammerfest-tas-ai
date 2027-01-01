"""Writes catalogue.js: what the tool knows of the game, read in its source.

python rng-manip/write_catalogue.py
"""

import json
from pathlib import Path
from xml.etree import ElementTree

import game_files

HERE = Path(__file__).resolve().parent
GAME = HERE.parent / "hammerfest-tas/games/hammerfest-deluxe/src"
CATALOGUE = HERE / "catalogue.js"

SILENT_LEVELS = range(2, 7)
"""Their enemies never roll the dice. The next one has apples, which roll at each frame."""
ENTERED_LEVELS = range(SILENT_LEVELS.start, SILENT_LEVELS.stop + 1)
GROUND = "1"
NOTHING = "0"
"""In the tiles of a level. Any other sign is a ray."""
COLUMNS = 20
ROWS = 25
LETTERS = {"C": 10, "R": 10, "Y": 6, "S": 5, "T": 5, "A": 10, "L": 4}
"""How many times each letter of CRYSTAL is in the draw."""


def read_catalogue() -> dict:
    return {
        "letters": [{"name": name, "weight": weight} for name, weight in LETTERS.items()],
        "levels": {level: _read_level(level) for level in ENTERED_LEVELS},
        "effects": _read_objects("special"),
        "points": _read_objects("score"),
    }


def in_javascript(catalogue: dict) -> str:
    return f"// Written by write_catalogue.py.\nexport default {json.dumps(catalogue, ensure_ascii=False, indent=1)};\n"


def _read_level(level: int) -> dict:
    root = ElementTree.parse(GAME / f"levels/adventure/level{level:03}.lvl").getroot()
    tiles = root.findtext("plateformes", "")
    return {"rows": _read_rows(tiles), "ray": _read_ray(tiles), "enemies": len(root.findall("badlist/bad"))}


def _read_rows(tiles: str) -> list[str]:
    """The file goes down each column. We write the rows, from the top, with # for the ground."""
    return [
        "".join("#" if tiles[column * ROWS + row] == GROUND else "." for column in range(COLUMNS))
        for row in range(ROWS)
    ]


def _read_ray(tiles: str) -> list[list[int]]:
    """The column and the row of each tile. Igor changes his bombs when he goes through it."""
    return [list(divmod(place, ROWS)) for place, tile in enumerate(tiles) if tile not in (GROUND, NOTHING)]


def _read_objects(kind: str) -> list[dict]:
    """In the order of the draw, without those that it can never give."""
    names = {
        item.get("id"): item.get("name") for item in ElementTree.parse(GAME / "locales/fr-FR/items.xml").iter("item")
    }
    commented = ElementTree.XMLParser(target=ElementTree.TreeBuilder(insert_comments=True))
    quest = ""
    objects = []
    for node in ElementTree.parse(GAME / f"{kind}_items.xml", commented).getroot():
        if node.tag is ElementTree.Comment:
            quest = (node.text or "").strip()
        elif int(node.get("id", "")) in game_files.FAMILIES_OF_A_COMPLETE_ACCOUNT:
            objects += [
                {
                    "id": int(item.get("id", "")),
                    "name": names[item.get("id")],
                    "rarity": int(item.get("rarity", "")),
                    "family": int(node.get("id", "")),
                    "quest": quest,
                }
                for item in node.findall("item")
                if item.get("rarity") != "0"
            ]
    return sorted(objects, key=lambda drawn: drawn["id"])


if __name__ == "__main__":
    CATALOGUE.write_text(in_javascript(read_catalogue()))
