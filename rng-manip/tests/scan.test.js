import assert from "node:assert/strict";
import { test } from "node:test";

import { advanceBy } from "../dice.js";
import { Journey } from "../journey.js";
import { ROLLS_OF_A_FALL } from "../level.js";
import { requestFor, scan, strangersLeftBy } from "../scan.js";
import { completeStock, gameAt, levelNumbered } from "./games.js";

const game = { levels: { 2: levelNumbered(2) }, stock: completeStock };
const MARGIN = 100_000;

const after = (falls, sighting) => {
  const journey = falls.reduce((told, cell) => told.with({ type: "fall", cell }), Journey.at(2, game));
  return (sighting ? journey.with({ type: "sighting", sighting }) : journey).situation;
};
const scanAround = (state, request) => scan(request, { from: state - MARGIN, to: state + MARGIN });

test("with the objects, the search starts from the entry of the level", () => {
  const { falls, sighting, beforeTheEntry, afterEachFall } = gameAt(2);
  const found = scanAround(beforeTheEntry, requestFor(after(falls, sighting)));
  assert.deepEqual(found, [afterEachFall.at(-1)]);
});

test("without them, it starts from the first letter after the stars", () => {
  const { falls, afterEachFall } = gameAt(2);
  const found = scanAround(advanceBy(afterEachFall[1], -ROLLS_OF_A_FALL), requestFor(after(falls)));
  assert.deepEqual(found, [afterEachFall.at(-1)]);
});

test("the objects need less letters", () => {
  const { falls, sighting } = gameAt(2);
  assert.ok(strangersLeftBy(after(falls, sighting), completeStock) < 1);
  assert.ok(strangersLeftBy(after(falls), completeStock) > 1);
});

test("a level without letters cannot be searched", () => {
  assert.equal(requestFor(after([])), null);
  assert.equal(requestFor(after([null, null, null])), null);
});
