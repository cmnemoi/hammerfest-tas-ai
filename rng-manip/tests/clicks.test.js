import assert from "node:assert/strict";
import { test } from "node:test";

import { chanceOfAClick, chanceOfARoughClick, isAMistake, usualChanceOfAClick } from "../site/domain/clicks.js";
import { advanceBy } from "../site/domain/dice.js";
import { ROLLS_OF_A_FALL } from "../site/domain/level.js";
import { beside, gameAt } from "./games.js";

const { level, falls, afterEachFall } = gameAt(2);
const [, cell] = falls;
const beforeTheLetter = advanceBy(afterEachFall[1], -ROLLS_OF_A_FALL);

test("the right place is the likeliest click, then the one beside it", () => {
  const right = chanceOfAClick(cell, level, beforeTheLetter);
  const near = chanceOfAClick(beside(cell, level), level, beforeTheLetter);
  assert.ok(right > near);
  assert.ok(!isAMistake(near));
});

test("a click far away is a mistake, but it is still possible", () => {
  const far = level.places.find((place) => Math.abs(place - cell) > 30);
  const chance = chanceOfAClick(far, level, beforeTheLetter);
  assert.ok(isAMistake(chance));
  assert.ok(chance > 0);
});

test("a letter that nobody saw tells nothing", () => {
  assert.equal(chanceOfAClick(null, level, beforeTheLetter), 1);
  assert.equal(usualChanceOfAClick(null, level), 1);
});

test("a rough click anywhere near the letter still tells it from the far ones", () => {
  const near = beside(cell, level);
  const far = level.places.at(-1);
  assert.ok(chanceOfARoughClick(near, level, beforeTheLetter) > 10 * chanceOfARoughClick(far, level, beforeTheLetter));
});
