import assert from "node:assert/strict";
import { test } from "node:test";

import { Level } from "../site/domain/level.js";
import { levelNumbered } from "./games.js";

const levelWithRows = (...rows) => {
  const empty = ".".repeat(20);
  return new Level({ rows: [...rows, ...Array(25 - rows.length).fill(empty)], enemies: 1 });
};
const ground = "#".repeat(20);
const empty = ".".repeat(20);

test("a letter falls on the first ground below it", () => {
  assert.equal(levelWithRows(empty, empty, empty, ground).landingOf(6, 1), Level.cellAt(6, 2));
});

test("a letter that appears in a platform is put on it", () => {
  assert.equal(levelWithRows(empty, empty, empty, ground).landingOf(6, 3), Level.cellAt(6, 2));
});

test("a letter that appears in a wall goes to the next ground, even above it", () => {
  assert.equal(levelWithRows(empty, empty, ground, ground).landingOf(6, 3), Level.cellAt(6, 1));
});

test("a letter without ground below it comes back from the top", () => {
  assert.equal(levelWithRows(empty, empty, empty, ground).landingOf(6, 20), Level.cellAt(6, 2));
});

test("a column without ground has no place for a letter", () => {
  assert.equal(levelWithRows(empty).landingOf(6, 20), null);
});

test("level 2 has the places that we see in the game", () => {
  const places = levelNumbered(2).places;
  assert.ok(places.includes(Level.cellAt(3, 8)));
  assert.ok(places.includes(Level.cellAt(0, 11)));
  assert.ok(!places.includes(Level.cellAt(10, 8)));
});

test("the chances of the places add up to one", () => {
  const level = levelNumbered(2);
  const total = level.places.reduce((sum, cell) => sum + level.chanceOf(cell), 0);
  assert.ok(Math.abs(total - 1) < 1e-9);
});
