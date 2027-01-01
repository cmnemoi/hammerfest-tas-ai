import assert from "node:assert/strict";
import { test } from "node:test";

import { Dice, advanceBy } from "../site/domain/dice.js";
import { gameAt } from "./games.js";

test("a roll without faces leaves the dice still", () => {
  const dice = new Dice(1467712176);
  dice.roll(0);
  assert.equal(dice.state, 1467712176);
});

test("the dice move like those of the real game", () => {
  const { beforeTheEntry, afterTheEntry } = gameAt(2);
  assert.equal(advanceBy(beforeTheEntry, 7), afterTheEntry);
});

test("the second roll of a letter is its column", () => {
  const { afterEachFall } = gameAt(2);
  const dice = new Dice(afterEachFall[3]);
  dice.roll(25);
  assert.equal(dice.roll(20), 4);
});

test("the dice can go back", () => {
  const { beforeTheEntry, afterTheEntry, afterEachFall } = gameAt(2);
  assert.equal(advanceBy(afterTheEntry, -7), beforeTheEntry);
  assert.equal(advanceBy(advanceBy(afterEachFall[1], -1000), 1000), afterEachFall[1]);
});
