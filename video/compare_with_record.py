"""Films a plan next to the record, on the same clock.

The clock starts when Igor leaves the previous level. The plan is either a folder of pictures of
the real game, or the frames printed by `tas/fast/frames`, drawn on the background of the video.

Usage: compare_with_record.py RECORD.mp4 LEVEL PLAN OUTPUT.mp4 IDEA
"""

import json
import subprocess
import sys
from collections.abc import Iterator
from dataclasses import dataclass, field
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageEnhance, ImageFont

ROOT = Path(__file__).resolve().parents[1]
SPRITES = ROOT / "video/sprites"
FONTS = Path("/usr/share/fonts/opentype/inter")

RECORD_FRAMES_PER_SECOND = 30
GAME_FRAMES_PER_SECOND = 40
GAME_WIDTH = 420
BORDER_OF_THE_GAME = 10
PANEL = (504, 624)
SCALE = PANEL[0] / GAME_WIDTH
GAME_IN_THE_RECORD = (145, 0, 436, 360)

CANVAS = (1040, 760)
PANEL_TOP = 66
RECORD_LEFT = 8
PLAN_LEFT = CANVAS[0] - PANEL[0] - 8
SECONDS_SHOWN_AFTER_THE_END = 1.2

FRAMES_BETWEEN_LEVELS = 66
SECONDS_WITHOUT_ENEMIES = 2.7
BLAST_RADIUS = 60
BLAST_FRAMES = 14
LONGEST_BOMB_MOVE = 25
ICE_HALF_WIDTH = 17
BOMB_RADIUS = 11

DONE, WARNING, DISCREET, BACKGROUND = "#7fe39a", "#ffc66b", "#aaaabb", "#14161c"
BOMB_COLOURS = {1: "white", 2: "#444444", 3: "#58a6ff", 4: "#6fdc6f", 5: "#ff6b5e"}
FRUITS = {"cherry": "Cerise1", "orange": "Orange1", "apple": "Pomme1", "banana": "Banane1"}
FRUIT_SCALE = 1.12
RUNNING_PICTURES = 8


def font(size: int, weight: str = "Bold") -> ImageFont.FreeTypeFont:
    return ImageFont.truetype(FONTS / f"Inter-{weight}.otf", size)


def sprite(name: str, scale: float) -> Image.Image:
    picture = Image.open(SPRITES / f"{name}.png").convert("RGBA")
    return picture.resize((round(picture.width * scale), round(picture.height * scale)), Image.LANCZOS)


def dimmed(picture: Image.Image) -> Image.Image:
    return ImageEnhance.Brightness(picture).enhance(0.4)


class Record:
    """The part of the record video that shows one level."""

    def __init__(self, video: Path, level: int):
        splits = json.loads((ROOT / "analysis/splits.json").read_text())
        position = [number for number, _ in splits].index(level)
        self.first_frame = splits[position][1]
        self.video = video
        self.duration = (splits[position + 1][1] - self.first_frame) / RECORD_FRAMES_PER_SECOND

    def pictures(self) -> Iterator[Image.Image]:
        left, top, right, bottom = GAME_IN_THE_RECORD
        crop = f"format=rgb24,crop={right - left}:{bottom - top}:{left}:{top}"
        filters = f"{crop},scale={PANEL[0]}:{PANEL[1]}:flags=lanczos,fps={GAME_FRAMES_PER_SECOND}"
        yield from self._decode(0, self.duration, filters, PANEL)

    def background(self) -> Image.Image:
        """The level without anyone: what most pictures have in common."""
        left, top, right, bottom = GAME_IN_THE_RECORD
        size = (right - left, bottom - top)
        length = self.duration - SECONDS_WITHOUT_ENEMIES - 0.3
        crop = f"format=rgb24,crop={size[0]}:{size[1]}:{left}:{top}"
        pictures = np.stack([np.asarray(p) for p in self._decode(SECONDS_WITHOUT_ENEMIES, length, crop, size)])
        return Image.fromarray(np.median(pictures, axis=0).astype(np.uint8)).resize(PANEL, Image.LANCZOS)

    def _decode(self, start: float, length: float, filters: str, size: tuple[int, int]) -> Iterator[Image.Image]:
        beginning = self.first_frame / RECORD_FRAMES_PER_SECOND + start
        command = ["ffmpeg", "-v", "error", "-ss", f"{beginning:.4f}", "-t", f"{length:.4f}", "-i", str(self.video)]
        command += ["-vf", filters, "-f", "rawvideo", "-pix_fmt", "rgb24", "-"]
        with subprocess.Popen(command, stdout=subprocess.PIPE) as decoder:
            while pixels := decoder.stdout.read(size[0] * size[1] * 3):
                yield Image.frombytes("RGB", size, pixels)


class RealGame:
    """Pictures of the real game, one per frame, from the exit of the previous level on."""

    label, colour = "Vrai jeu (Ruffle)", DONE

    def __init__(self, folder: Path):
        self.files = sorted(folder.glob("*.png"))
        self.duration = len(self.files) / GAME_FRAMES_PER_SECOND

    def pictures(self) -> Iterator[Image.Image]:
        for file in self.files:
            yield Image.open(file).convert("RGB").resize(PANEL, Image.LANCZOS)


@dataclass
class Blast:
    x: float
    y: float
    age: int = 0


@dataclass
class DrawnPlan:
    """A plan of the fast copy of the game, drawn on the background of the level."""

    frames: list[list[dict]]
    background: Image.Image
    blasts: list[Blast] = field(default_factory=list)

    label, colour = "Plan calculé, chance choisie", WARNING

    def __post_init__(self):
        self.duration = (FRAMES_BETWEEN_LEVELS + len(self.frames)) / GAME_FRAMES_PER_SECOND
        self.fruits = {kind: sprite(name, SCALE * FRUIT_SCALE) for kind, name in FRUITS.items()}
        self.running = [sprite(f"run{number}", SCALE) for number in range(RUNNING_PICTURES)]
        self.flying = sprite("air1", SCALE)

    def pictures(self) -> Iterator[Image.Image]:
        for _ in range(FRAMES_BETWEEN_LEVELS):
            yield dimmed(self.background)
        previous = self.frames[0]
        for number, entities in enumerate(self.frames):
            self._notice_blasts(previous, entities)
            yield self._draw(number, previous, entities)
            previous = entities

    def _notice_blasts(self, previous: list[dict], entities: list[dict]):
        self.blasts = [Blast(b.x, b.y, b.age + 1) for b in self.blasts if b.age + 1 < BLAST_FRAMES]
        old_bombs, bombs = only_bombs(previous), only_bombs(entities)
        if len(bombs) >= len(old_bombs):
            # A bomb that is no longer in sight took a teleporter.
            return
        for old in old_bombs:
            if not any(is_the_same_bomb(old, bomb) for bomb in bombs):
                self.blasts.append(Blast(old["x"], old["y"]))

    def _draw(self, number: int, previous: list[dict], entities: list[dict]) -> Image.Image:
        picture = self.background.copy()
        pen = ImageDraw.Draw(picture, "RGBA")
        for blast in self.blasts:
            draw_blast(pen, blast)
        igor, *others = entities
        for entity in others:
            x, y = on_the_panel(entity)
            if entity["kind"] == "bomb":
                draw_ball(pen, x, y, BOMB_RADIUS * SCALE, BOMB_COLOURS[entity["weapon"]])
            elif entity["kind"] == "seed":
                draw_ball(pen, x, y, 5, "#ffe08a")
            else:
                self._draw_enemy(picture, pen, entity)
        stand(picture, self._igor_sprite(number, previous[0], igor), *on_the_panel(igor))
        return picture

    def _draw_enemy(self, picture: Image.Image, pen: ImageDraw.ImageDraw, enemy: dict):
        x, y = on_the_panel(enemy)
        fruit = self.fruits[enemy["kind"]]
        stand(picture, fruit.rotate(180) if enemy["state"] == "dying" else fruit, x, y)
        if enemy["state"] == "frozen":
            half = ICE_HALF_WIDTH * SCALE
            ice = (x - half, y - 2 * half, x + half, y)
            pen.rounded_rectangle(ice, 8, fill=(150, 215, 255, 130), outline=(235, 250, 255), width=3)

    def _igor_sprite(self, number: int, before: dict, igor: dict) -> Image.Image:
        is_running = abs(before["x"] - igor["x"]) > 1
        if before["y"] != igor["y"]:
            picture = self.flying
        else:
            picture = self.running[number // 3 % RUNNING_PICTURES if is_running else 0]
        return picture.transpose(Image.FLIP_LEFT_RIGHT) if igor["facing"] < 0 else picture


def only_bombs(entities: list[dict]) -> list[dict]:
    return [entity for entity in entities if entity["kind"] == "bomb"]


def is_the_same_bomb(old: dict, new: dict) -> bool:
    return abs(old["x"] - new["x"]) < LONGEST_BOMB_MOVE and abs(old["y"] - new["y"]) < LONGEST_BOMB_MOVE


def on_the_panel(entity: dict) -> tuple[float, float]:
    return (entity["x"] + BORDER_OF_THE_GAME) * SCALE, entity["y"] * SCALE


def stand(picture: Image.Image, character: Image.Image, x: float, y: float):
    picture.paste(character, (round(x - character.width / 2), round(y - character.height)), character)


def draw_ball(pen: ImageDraw.ImageDraw, x: float, y: float, radius: float, colour: str):
    pen.ellipse((x - radius, y - 2 * radius, x + radius, y), fill=colour, outline="black", width=2)


def draw_blast(pen: ImageDraw.ImageDraw, blast: Blast):
    radius = BLAST_RADIUS * SCALE * min(1, 0.45 + blast.age / 6)
    strength = 1 - blast.age / BLAST_FRAMES
    x, y = (blast.x + BORDER_OF_THE_GAME) * SCALE, (blast.y - BOMB_RADIUS) * SCALE
    edge = (x - radius, y - radius, x + radius, y + radius)
    pen.ellipse(edge, fill=(200, 235, 255, int(150 * strength)), outline=(255, 255, 255, int(255 * strength)), width=3)


def write_time(pen: ImageDraw.ImageDraw, left: int, seconds: float, duration: float):
    is_over = seconds >= duration
    text = f"{min(seconds, duration):.2f} s".replace(".", ",") + (" - sorti" if is_over else "")
    place = (left + PANEL[0] / 2, PANEL_TOP + PANEL[1] + 34)
    pen.text(place, text, font=font(34), fill=DONE if is_over else "white", anchor="mm")


def held_on_last_picture(pictures: Iterator[Image.Image]) -> Iterator[Image.Image]:
    for picture in pictures:
        yield picture
    last = dimmed(picture)
    while True:
        yield last


def film(level: int, record: Record, plan: RealGame | DrawnPlan, idea: str, output: Path):
    length = max(record.duration, plan.duration) + SECONDS_SHOWN_AFTER_THE_END
    recorded, planned = held_on_last_picture(record.pictures()), held_on_last_picture(plan.pictures())
    command = ["ffmpeg", "-v", "error", "-y", "-f", "rawvideo", "-pix_fmt", "rgb24", "-s", f"{CANVAS[0]}x{CANVAS[1]}"]
    command += ["-r", str(GAME_FRAMES_PER_SECOND), "-i", "-", "-c:v", "libx264", "-crf", "24", "-pix_fmt", "yuv420p"]
    with subprocess.Popen([*command, str(output)], stdin=subprocess.PIPE) as encoder:
        for number in range(int(length * GAME_FRAMES_PER_SECOND)):
            seconds = number / GAME_FRAMES_PER_SECOND
            canvas = Image.new("RGB", CANVAS, BACKGROUND)
            pen = ImageDraw.Draw(canvas)
            canvas.paste(next(recorded), (RECORD_LEFT, PANEL_TOP))
            canvas.paste(next(planned), (PLAN_LEFT, PANEL_TOP))
            pen.text((RECORD_LEFT + 2, 6), f"Niveau {level}", font=font(26), fill="white")
            pen.text((RECORD_LEFT + 2, 38), "Record (gsk8)", font=font(19, "Medium"), fill=DISCREET)
            pen.text((PLAN_LEFT + 2, 8), idea, font=font(19, "Medium"), fill="white")
            pen.text((PLAN_LEFT + 2, 38), plan.label, font=font(19, "Medium"), fill=plan.colour)
            write_time(pen, RECORD_LEFT, seconds, record.duration)
            write_time(pen, PLAN_LEFT, seconds, plan.duration)
            encoder.stdin.write(canvas.tobytes())


def main(video: str, level: str, plan: str, output: str, idea: str):
    record = Record(Path(video), int(level))
    if Path(plan).is_dir():
        shown = RealGame(Path(plan))
    else:
        frames = [json.loads(line) for line in Path(plan).read_text().splitlines()]
        shown = DrawnPlan(frames, record.background())
    film(int(level), record, shown, idea, Path(output))
    print(f"level {level}: record {record.duration:.2f} s, plan {shown.duration:.2f} s")


if __name__ == "__main__":
    main(*sys.argv[1:])
