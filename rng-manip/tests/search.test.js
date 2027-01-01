import assert from "node:assert/strict";
import { test } from "node:test";

import { advanceBy } from "../dice.js";
import { ROLLS_OF_A_FALL } from "../level.js";
import { searchByLetters, searchByObjects, strangersExpected } from "../search.js";
import { SILENT_LEVELS, completeStock, gameAt } from "./games.js";

const MARGIN = 200_000;
const around = (state) => ({ from: Math.max(1, state - MARGIN), to: state + MARGIN });

/** The rolls of the stars are over at the second letter. */
const CLEAN = 1;
const beforeTheLetters = (game) => advanceBy(game.afterEachFall[CLEAN], -ROLLS_OF_A_FALL);

for (const number of SILENT_LEVELS) {
  test(`four letters of level ${number} find the dice`, () => {
    const game = gameAt(number);
    const found = searchByLetters({ falls: game.falls.slice(CLEAN), level: game.level }, around(beforeTheLetters(game)));
    assert.ok(found.includes(game.afterEachFall.at(-1)));
  });

  test(`the objects and the letters of level ${number} find the dice`, () => {
    const game = gameAt(number);
    const clues = { sighting: game.sighting, falls: game.falls, level: game.level, stock: completeStock };
    assert.ok(searchByObjects(clues, around(game.beforeTheEntry)).includes(game.afterEachFall.at(-1)));
  });
}

test("a letter that nobody saw does not stop the search", () => {
  const game = gameAt(2);
  const falls = [game.falls[1], null, game.falls[3], game.falls[4]];
  const found = searchByLetters({ falls, level: game.level }, around(beforeTheLetters(game)));
  assert.ok(found.includes(game.afterEachFall.at(-1)));
});

test("Igor may roll the dice once when he is bored", () => {
  const game = gameAt(2);
  const last = game.afterEachFall.at(-1);
  const bored = advanceBy(last, 1);
  const falls = [...game.falls.slice(CLEAN), landingAfter(bored, game)];
  const range = around(beforeTheLetters(game));
  assert.ok(searchByLetters({ falls, level: game.level, mayBeBored: true }, range).includes(advanceBy(bored, ROLLS_OF_A_FALL)));
});

test("letters that do not fit find nothing near the dice", () => {
  const game = gameAt(2);
  const wrong = [game.falls[1], game.falls[1], game.falls[1], game.falls[1], game.falls[1]];
  assert.deepEqual(searchByLetters({ falls: wrong, level: game.level }, { from: 1, to: MARGIN }), []);
});

test("each letter leaves fewer strangers", () => {
  const game = gameAt(2);
  const four = strangersExpected({ falls: game.falls.slice(CLEAN), level: game.level });
  const three = strangersExpected({ falls: game.falls.slice(CLEAN, 4), level: game.level });
  assert.ok(four < three / 10);
  assert.ok(four > 1);
});

function landingAfter(state, game) {
  for (const cell of game.level.places) {
    if (game.level.receives(cell, state)) return cell;
  }
  throw new Error("The letter falls nowhere");
}
