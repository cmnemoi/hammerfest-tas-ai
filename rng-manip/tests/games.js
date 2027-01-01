// The games of the real Hammerfest that the tests compare the tool with. See record_levels.py.
import { readFileSync } from "node:fs";

import catalogue from "../site/domain/catalogue.js";
import { Level } from "../site/domain/level.js";
import { Stock } from "../site/domain/stock.js";

export const SILENT_LEVELS = [2, 3, 4, 5, 6];
export const completeStock = Stock.ofEveryQuest();

export const levels = Object.fromEntries(Object.entries(catalogue.levels).map(([number, level]) => [number, new Level(level)]));

export function levelNumbered(number) {
  return levels[number];
}

export function gameAt(number, { player = "" } = {}) {
  const recording = JSON.parse(readFileSync(new URL(`recordings/level_${number}${player}.json`, import.meta.url), "utf8"));
  return {
    level: levelNumbered(number),
    beforeTheEntry: recording.dice_before,
    afterTheEntry: recording.dice_after_the_entry,
    sighting: {
      letter: catalogue.letters[recording.falls[0].letter].name,
      effect: recording.effect,
      points: recording.points,
    },
    falls: recording.falls.map(({ column, row }) => Level.cellAt(column, row)),
    afterEachFall: recording.falls.map(({ dice }) => dice),
  };
}

/** Where a player who is not precise clicks. */
export function beside(cell, level) {
  return [cell + 1, cell - 1].find((next) => level.places.includes(next));
}
