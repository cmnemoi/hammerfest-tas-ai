import assert from "node:assert/strict";
import { test } from "node:test";

import { Chances } from "../site/domain/chances.js";
import { keyOf, requestFor, scan } from "../site/domain/scan.js";
import { completeStock, gameAt } from "./games.js";

const MARGIN = 100_000;
const { falls, sighting, beforeTheEntry, afterEachFall } = gameAt(2);
const requestWith = (clues) => requestFor({ level: 2, falls: falls.slice(0, 2), sighting, ...clues }, completeStock);

test("with the objects and two letters, the search finds the dice", () => {
  const found = scan(requestWith({}), { from: beforeTheEntry - MARGIN, to: beforeTheEntry + MARGIN });
  assert.equal(Chances.among(found).likeliest, afterEachFall[1]);
});

test("without enough clues, there is nothing to search", () => {
  assert.equal(requestWith({ sighting: { ...sighting, effect: null } }), null);
  assert.equal(requestWith({ falls: falls.slice(0, 1) }), null);
  assert.equal(requestWith({ falls: [null, null], sighting: { ...sighting, points: null } }), null);
});

test("the same clues have the same key", () => {
  assert.equal(keyOf(requestWith({})), keyOf(requestWith({})));
  assert.notEqual(keyOf(requestWith({})), keyOf(requestWith({ falls })));
});
