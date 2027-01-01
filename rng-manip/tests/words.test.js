import assert from "node:assert/strict";
import { test } from "node:test";

import { COSTS } from "../site/domain/costs.js";
import catalogue from "../site/domain/catalogue.js";
import { SURPRISES, fightInWords, letterOnTheBubble, orderToKill, orderToLeave, whenToKill } from "../site/page/words.js";

test("an order is short and says how many", () => {
  assert.equal(orderToKill(1), "Tue l'ennemi");
  assert.equal(orderToKill(2), "Tue les 2 ennemis, un par un");
  assert.equal(orderToLeave(0), "Sors du niveau");
  assert.equal(orderToLeave(1), "Fais exploser 1 bombe, puis sors");
  assert.equal(orderToLeave(23), "Fais exploser 23 bombes, puis sors");
});

test("a fight is repeated to the player without what did not happen", () => {
  assert.equal(fightInWords({ bombs: 3, landings: 1, letters: 0 }), "3 bombes, 1 contact avec une plateforme");
  assert.equal(fightInWords({ bombs: 1, landings: 0, letters: 2 }), "1 bombe, 2 lettres");
});

test("the tool knows the cost of each surprise", () => {
  for (const { type } of SURPRISES) assert.ok(type in COSTS || type === "doubleKill", type);
});

test("a letter has the name that the game shows, which is not English", () => {
  assert.equal(catalogue.letters.map(({ name }) => letterOnTheBubble(name)).join(""), "CRISTAL");
});

test("the order to kill says when", () => {
  assert.equal(whenToKill({ isHurried: true }, "Tue l'ennemi"), "Vite : tue l'ennemi");
  assert.equal(whenToKill({ isAfterTheStars: true }, "Tue l'ennemi"), "Attends la lettre de 20 secondes, puis tue l'ennemi");
  assert.equal(whenToKill({}, "Tue l'ennemi"), "Tue l'ennemi");
});
