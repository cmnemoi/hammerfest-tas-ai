import assert from "node:assert/strict";
import { test } from "node:test";

import { Chances } from "../site/domain/chances.js";
import { chanceOfAClick } from "../site/domain/clicks.js";
import { advanceBy } from "../site/domain/dice.js";
import { ROLLS_OF_A_FALL } from "../site/domain/level.js";
import { statesAfterTheStars } from "../site/domain/stars.js";
import { SILENT_LEVELS, beside, gameAt } from "./games.js";

for (const number of SILENT_LEVELS) {
  test(`we can follow the dice through the stars of level ${number}`, () => {
    const game = gameAt(number);
    assert.equal(afterTheSecondLetter(game, game.falls[0]), game.afterEachFall[1]);
  });
}

test("we can follow the dice when nobody saw the first letter", () => {
  const game = gameAt(2);
  assert.equal(afterTheSecondLetter(game, null), game.afterEachFall[1]);
});

test("we can follow the dice when the player clicks beside the first letter", () => {
  const game = gameAt(2);
  assert.equal(afterTheSecondLetter(game, beside(game.falls[0], game.level)), game.afterEachFall[1]);
});

function afterTheSecondLetter(game, firstCell) {
  const dice = Chances.among(statesAfterTheStars(game.afterTheEntry, firstCell, game.level)).given((state) => chanceOfAClick(game.falls[1], game.level, state));
  return advanceBy(dice.likeliest, ROLLS_OF_A_FALL);
}
