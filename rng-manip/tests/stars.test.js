import assert from "node:assert/strict";
import { test } from "node:test";

import { statesAfterTheStars } from "../stars.js";
import { SILENT_LEVELS, gameAt } from "./games.js";

for (const number of SILENT_LEVELS) {
  test(`we can follow the dice through the stars of level ${number}`, () => {
    const game = gameAt(number);
    const states = statesAfterTheStars(game.afterTheEntry, game.falls.slice(0, 2), game.level);
    assert.ok(states.includes(game.afterEachFall[1]));
  });
}

test("we can follow the dice when nobody saw the first letter", () => {
  const game = gameAt(2);
  const states = statesAfterTheStars(game.afterTheEntry, [null, game.falls[1]], game.level);
  assert.ok(states.includes(game.afterEachFall[1]));
});
