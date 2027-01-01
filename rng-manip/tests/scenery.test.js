import assert from "node:assert/strict";
import { existsSync } from "node:fs";
import { test } from "node:test";

import catalogue from "../catalogue.js";
import { POSES, drawingAt, levelAt } from "../scenery.js";

const LAST_LEVEL_WITH_A_QUESTION = 6;
const isThere = (address) => existsSync(new URL(`../${address}`, import.meta.url));

test("Igor has a pose for each step", () => {
  const steps = ["start", "effect", "letter", "letterName", "points", "kill", "leave", "promise", "won", "wait", "lost", "over"];
  for (const step of steps) assert.ok(isThere(drawingAt(POSES[step])), step);
});

test("each level where the player shows a letter has its photograph", () => {
  const levels = Object.keys(catalogue.levels).filter((level) => level <= LAST_LEVEL_WITH_A_QUESTION);
  for (const level of levels) assert.ok(isThere(levelAt(level)), level);
});
