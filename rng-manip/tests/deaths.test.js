import assert from "node:assert/strict";
import { test } from "node:test";

import { advanceBy } from "../dice.js";
import { gameAt } from "./games.js";
import { BRAVE, PRECISE, Player } from "./players.js";

const GAMES = 12;
const ROLLS_BETWEEN_GAMES = 50_000;
const starts = Array.from({ length: GAMES }, (_, index) => advanceBy(gameAt(2).beforeTheEntry, index * ROLLS_BETWEEN_GAMES));
const isOver = ({ step }) => ["promise", "over"].includes(step.kind);
const mustDie = ({ step }) => step.kind === "die";

/** A game where an object is only within reach of a player who loses a life. */
function whoMustDie() {
  return starts.map((start) => new Player(start, BRAVE).obeysUntil((player) => mustDie(player) || isOver(player))).find(mustDie);
}

test("the tool never asks to die when the player wants to keep their lives", () => {
  for (const start of starts.slice(0, 4)) {
    new Player(start, PRECISE).obeysUntil((player) => {
      assert.notEqual(player.step.kind, "die");
      return isOver(player);
    });
  }
});

test("the player stays in the level after a death, and a letter tells where the dice are", () => {
  const player = whoMustDie();
  const { level } = player;
  player.obeys();
  assert.equal(player.step.kind, "letter");
  player.obeysUntil(({ step }) => step.kind === "kill");
  assert.equal(player.level, level);
  assert.ok(player.situation.isSure);
  assert.equal(player.situation.state, player.state);
});

test("the enemies stay alive until the death, and die after it", () => {
  const player = whoMustDie();
  assert.ok(player.step.enemies > 0);
  player.obeysUntil(({ step }) => step.kind === "kill").obeys();
  assert.equal(player.step.kind, "leave");
});

test("the tool asks for no more lives than the player gives", () => {
  const player = whoMustDie().obeys().obeysUntil((played) => mustDie(played) || isOver(played));
  assert.ok(isOver(player));
});

test("the object comes after the death, in the next level", () => {
  const player = whoMustDie();
  const { level } = player;
  player.obeysUntil(isOver);
  assert.equal(player.step.kind, "promise");
  assert.equal(player.level, level + 1);
  assert.ok([player.drawn.effect, player.drawn.points].includes(player.step.object.id));
});
