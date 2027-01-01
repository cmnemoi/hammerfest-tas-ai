import assert from "node:assert/strict";
import { test } from "node:test";

import catalogue from "../site/domain/catalogue.js";
import { Dice } from "../site/domain/dice.js";
import { enterLevel } from "../site/domain/entry.js";
import { Stock } from "../site/domain/stock.js";
import { SILENT_LEVELS, completeStock, gameAt } from "./games.js";

test("a player who did no quest draws other objects with the same dice", () => {
  const game = gameAt(3, { player: "_without_quests" });
  const withoutQuests = Stock.without(catalogue.quests.map(({ id }) => id));
  assert.deepEqual(enterLevel(new Dice(game.beforeTheEntry), game.level, withoutQuests), game.sighting);
  assert.notDeepEqual(enterLevel(new Dice(game.beforeTheEntry), game.level, completeStock), game.sighting);
});

for (const number of SILENT_LEVELS) {
  test(`the dice before level ${number} tell its letter and its objects`, () => {
    const game = gameAt(number);
    const dice = new Dice(game.beforeTheEntry);
    assert.deepEqual(enterLevel(dice, game.level, completeStock), game.sighting);
    assert.equal(dice.state, game.afterTheEntry);
  });
}
