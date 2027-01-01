"""Writes the drawings of the game that the page shows, in pictures/.

python rng-manip/write_pictures.py SPRITES

SPRITES is a folder where ffdec wrote the sprites of game.swf, one folder each, with one PNG per frame:
java -jar ffdec-cli.jar -selectid 1123,1680,2380,2497,2575,3465,3735 -zoom 5 -format sprite:png -export sprite SPRITES game.swf
"""

import sys
from collections.abc import Sequence
from itertools import batched
from pathlib import Path

from PIL import Image
from record_levels import FIRST_ID_OF_POINTS
from write_catalogue import LETTERS, read_catalogue

PICTURES = Path(__file__).resolve().parent / "pictures"
CELL = 72
MARGIN = 2
CELLS_IN_A_ROW = 16
"""pictures.js reads the sheets with the same number."""

IGOR, BOMB, BUBBLE, SPARKLE, EFFECT, POINTS, CHERRY = (1123, 1680, 2380, 2497, 2575, 3465, 3735)
"""The numbers of the sprites in game.swf."""

ZOOM_OF_THE_EXPORT = 5
ZOOM = 4
DRAWINGS = {
    "igor-walks": (IGOR, 2),
    "igor-stands": (IGOR, 9),
    "igor-is-ready": (IGOR, 10),
    "igor-falls": (IGOR, 14),
    "igor-throws": (IGOR, 18),
    "igor-laughs": (IGOR, 20),
    "igor-wins": (IGOR, 21),
    "igor-hides": (IGOR, 22),
    "bomb": (BOMB, 2),
    "sparkle": (SPARKLE, 3),
    "cherry": (CHERRY, 1),
    "frozen-cherry": (CHERRY, 3),
}


class Sprites:
    def __init__(self, folder: Path) -> None:
        self._folder = folder

    def draw(self, sprite: int, frame: int) -> Image.Image:
        [folder] = [*self._folder.glob(f"DefineSprite_{sprite}"), *self._folder.glob(f"DefineSprite_{sprite}_*")]
        picture = Image.open(folder / f"{frame}.png").convert("RGBA")
        return picture.crop(picture.getbbox())


def draw_objects(sprites: Sprites) -> Image.Image:
    catalogue = read_catalogue()
    effects = [sprites.draw(EFFECT, drawn["id"] + 1) for drawn in catalogue["effects"]]
    points = [sprites.draw(POINTS, drawn["id"] - FIRST_ID_OF_POINTS + 1) for drawn in catalogue["points"]]
    return _sheet_of([*effects, *points])


def draw_letters(sprites: Sprites) -> Image.Image:
    return _sheet_of([sprites.draw(BUBBLE, number + 1) for number in range(len(LETTERS))])


def _sheet_of(pictures: Sequence[Image.Image]) -> Image.Image:
    rows = list(batched(pictures, CELLS_IN_A_ROW))
    sheet = Image.new("RGBA", (min(len(pictures), CELLS_IN_A_ROW) * CELL, len(rows) * CELL))
    for row, pictures_of_the_row in enumerate(rows):
        for column, picture in enumerate(pictures_of_the_row):
            fitted = _resized(picture, (CELL - 2 * MARGIN) / max(picture.size))
            corner = (column * CELL + (CELL - fitted.width) // 2, row * CELL + (CELL - fitted.height) // 2)
            sheet.paste(fitted, corner)
    return sheet


def _resized(picture: Image.Image, scale: float) -> Image.Image:
    return picture.resize((max(1, round(picture.width * scale)), max(1, round(picture.height * scale))))


def _save(picture: Image.Image, name: str) -> None:
    picture.save(PICTURES / f"{name}.webp", quality=75, method=6)


if __name__ == "__main__":
    sprites = Sprites(Path(sys.argv[1]))
    PICTURES.mkdir(exist_ok=True)
    _save(draw_objects(sprites), "objects")
    _save(draw_letters(sprites), "letters")
    for name, (sprite, frame) in DRAWINGS.items():
        _save(_resized(sprites.draw(sprite, frame), ZOOM / ZOOM_OF_THE_EXPORT), name)
