import assert from "node:assert/strict";
import { test } from "node:test";

import { Chances } from "../site/domain/chances.js";
import { Dice, advanceBy } from "../site/domain/dice.js";
import { enterLevel } from "../site/domain/entry.js";
import { search, searchThroughTwoLevels, strangersExpected } from "../site/domain/search.js";
import { usualStateAfterTheStars } from "../site/domain/stars.js";
import { SILENT_LEVELS, beside, completeStock, gameAt, levels } from "./games.js";

const MARGIN = 200_000;
const around = (state) => ({ from: Math.max(1, state - MARGIN), to: state + MARGIN });
const cluesOf = ({ sighting, falls, level }) => ({ sighting, falls, level, stock: completeStock });
const searchAround = (game, clues = {}) => Chances.among(search({ ...cluesOf(game), ...clues }, around(game.beforeTheEntry)));

for (const number of SILENT_LEVELS) {
  test(`the objects and the letters of level ${number} find the dice`, () => {
    const game = gameAt(number);
    assert.equal(searchAround(game).likeliest, game.afterEachFall.at(-1));
  });
}

test("two letters are enough, even with a click beside each of them", () => {
  const game = gameAt(2);
  const falls = game.falls.slice(0, 2).map((cell) => beside(cell, game.level));
  assert.ok(searchAround(game, { falls }).chanceOf(game.afterEachFall[1]) > 0);
});

test("a letter that nobody saw does not stop the search", () => {
  const game = gameAt(2);
  const falls = [game.falls[0], null, ...game.falls.slice(2)];
  assert.equal(searchAround(game, { falls }).likeliest, game.afterEachFall.at(-1));
});

test("letters that do not fit find nothing near the dice", () => {
  const game = gameAt(2);
  const far = game.level.places.filter((place) => game.falls.every((cell) => Math.abs(place - cell) > 2));
  assert.ok(searchAround(game, { falls: [far[0], far[0], far[0], far[0], far[0]] }).isImpossible);
});

test("each letter leaves fewer strangers", () => {
  const game = gameAt(2);
  const [two, three] = [2, 3].map((count) => strangersExpected({ ...cluesOf(game), falls: game.falls.slice(0, count) }));
  assert.ok(three < two / 10);
});

test("the objects of two levels find the dice without any place", () => {
  const game = gameAt(2);
  const ROLLS_OF_THE_FIGHT = 54;
  const dice = new Dice(advanceBy(usualStateAfterTheStars(game.afterTheEntry), ROLLS_OF_THE_FIGHT));
  const sighting = enterLevel(dice, levels[3], completeStock);
  const clues = {
    first: { sighting: game.sighting, level: game.level },
    passage: { hasStars: true, rolls: [[ROLLS_OF_THE_FIGHT - 1, 0.3], [ROLLS_OF_THE_FIGHT, 0.7]] },
    second: { sighting, level: levels[3] },
    stock: completeStock,
  };
  assert.equal(Chances.among(searchThroughTwoLevels(clues, around(game.beforeTheEntry))).likeliest, dice.state);
});
