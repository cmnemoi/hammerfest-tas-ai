"""Writes objects.webp: the picture of each object that the tool can name, one cell each, in the order of catalogue.js.

python rng-manip/write_pictures.py EFFECTS POINTS

EFFECTS and POINTS are folders of PNG, one per frame of the sprites `hammer_item_special` and `hammer_item_score` of
game.swf. ffdec writes them: java -jar ffdec-cli.jar -selectid 2575,3465 -zoom 2 -format sprite:png -export sprite OUT game.swf
"""

import sys
from pathlib import Path

from PIL import Image
from record_levels import FIRST_ID_OF_POINTS
from write_catalogue import read_catalogue

PICTURES = Path(__file__).resolve().parent / "objects.webp"
CELL = 72
MARGIN = 2
CELLS_IN_A_ROW = 16
"""page.js reads the sheet with the same number."""


def draw_sheet(effects: Path, points: Path) -> Image.Image:
    catalogue = read_catalogue()
    frames = [effects / _frame_of(drawn["id"]) for drawn in catalogue["effects"]]
    frames += [points / _frame_of(drawn["id"] - FIRST_ID_OF_POINTS) for drawn in catalogue["points"]]
    rows = -(-len(frames) // CELLS_IN_A_ROW)
    sheet = Image.new("RGBA", (CELLS_IN_A_ROW * CELL, rows * CELL))
    for index, frame in enumerate(frames):
        row, column = divmod(index, CELLS_IN_A_ROW)
        picture = _fitted(Image.open(frame).convert("RGBA"))
        corner = (column * CELL + (CELL - picture.width) // 2, row * CELL + (CELL - picture.height) // 2)
        sheet.paste(picture, corner)
    return sheet


def _frame_of(number: int) -> str:
    return f"{number + 1}.png"


def _fitted(picture: Image.Image) -> Image.Image:
    cropped = picture.crop(picture.getbbox())
    scale = (CELL - 2 * MARGIN) / max(cropped.size)
    return cropped.resize((max(1, round(cropped.width * scale)), max(1, round(cropped.height * scale))))


if __name__ == "__main__":
    draw_sheet(*map(Path, sys.argv[1:3])).save(PICTURES, quality=75, method=6)
