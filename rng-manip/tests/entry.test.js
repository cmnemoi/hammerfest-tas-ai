import assert from "node:assert/strict";
import { test } from "node:test";

import { Dice } from "../dice.js";
import { enterLevel } from "../entry.js";
import { SILENT_LEVELS, completeStock, gameAt } from "./games.js";

for (const number of SILENT_LEVELS) {
  test(`the dice before level ${number} tell its letter and its objects`, () => {
    const game = gameAt(number);
    const dice = new Dice(game.beforeTheEntry);
    assert.deepEqual(enterLevel(dice, game.level, completeStock), game.sighting);
    assert.equal(dice.state, game.afterTheEntry);
  });
}

test("a quest that is not done takes its objects out of the draw", () => {
  const withoutCards = completeStock.without([4]);
  assert.equal(withoutCards.effects.placesOf(35), null);
  assert.ok(withoutCards.effects.total < completeStock.effects.total);
});
