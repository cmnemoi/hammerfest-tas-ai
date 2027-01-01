import assert from "node:assert/strict";
import { test } from "node:test";

import { afterALetter } from "../site/domain/coach.js";
import { advanceBy } from "../site/domain/dice.js";
import { planRoutes } from "../site/domain/routes.js";
import { Stock } from "../site/domain/stock.js";
import { gameAt, levels } from "./games.js";
import { BRAVE, PRECISE, Player } from "./players.js";

const GAMES = 60;
const ROLLS_BETWEEN_GAMES = 50_000;
const starts = Array.from({ length: GAMES }, (_, index) => advanceBy(gameAt(2).beforeTheEntry, index * ROLLS_BETWEEN_GAMES));
const isOver = ({ step }) => ["promise", "over"].includes(step.kind);
const mustDie = ({ step }) => step.kind === "die";

const playsUntilADeath = (start) => new Player(start, BRAVE).obeysUntil((player) => mustDie(player) || isOver(player));
const startOfADeath = starts.find((start) => mustDie(playsUntilADeath(start)));

/** In a game where an object is only within reach of a player who loses a life. */
const whoMustDie = () => playsUntilADeath(startOfADeath);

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

test("a player who lost count of the bombs before the death finds the dice again", () => {
  for (const slip of [-3, 3]) {
    const player = whoMustDie();
    player.diesAfter(player.step.bombs + slip, { told: player.step.bombs });
    player.obeysUntil(({ step }) => step.kind === "kill");
    assert.ok(player.situation.isSure);
    assert.equal(player.situation.state, player.state);
  }
});

test("showing the letter that fell just before the death rarely loses the dice", () => {
  const BOMBS = 10;
  const findsTheDiceAgain = (start) => {
    const player = new Player(start, PRECISE).obeysUntil(({ situation }) => situation.phase === "following").diesAfter(BOMBS);
    player.tells(...afterALetter(player.step.number, player.letterBeforeTheDeath, player.situation));
    player.obeysUntil(({ step }) => step.kind !== "letter");
    return player.situation.state === player.state;
  };
  const players = starts.slice(0, 40);
  assert.ok(players.filter(findsTheDiceAgain).length >= players.length * 0.9);
});

test("the bombs before a death fill the time until the fireball, and no more", () => {
  const withoutTheSecondBomb = [0];
  const mostBombs = { "two bombs at once": [[], 38], "one bomb at once": [withoutTheSecondBomb, 22] };
  for (const [missingQuests, most] of Object.values(mostBombs)) {
    const game = { levels, stock: Stock.without(missingQuests), wanted: { kinds: ["effects", "points"], rarities: [5, 6] }, missingQuests };
    const falls = [null, null];
    const deaths = starts.flatMap((state) => planRoutes({ state, level: 2, enemies: 1, falls, secondsInTheLevel: 20, livesToLose: 3 }, game)).filter((route) => route.deaths > 0);
    assert.ok(deaths.length > 0);
    assert.equal(Math.max(...deaths.map(({ stages }) => stages[0].bombs)), most);
  }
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

/** In level 2, once the first two letters fell. */
const routesAfter = (deathsHere) =>
  starts.map((state) => planRoutes({ state, level: 2, enemies: 1, falls: [null, null], secondsInTheLevel: 20, deathsHere, livesToLose: 6 }, { levels, stock: Stock.without([]), wanted: { kinds: ["effects", "points"], rarities: [5, 6] } }));
const mostDeaths = (routes) => Math.max(...routes.flat().map(({ deaths }) => deaths));

test("nobody waits for the fireball more than four times in the same level", () => {
  assert.equal(mostDeaths(routesAfter(0)), 4);
  assert.equal(mostDeaths(routesAfter(3)), 1);
  assert.equal(mostDeaths(routesAfter(4)), 0);
});

test("the next level is better than a second death", () => {
  const choices = routesAfter(0).filter((routes) => routes.some(({ deaths }) => deaths <= 1));
  assert.ok(choices.length > 0);
  for (const [best] of choices) assert.ok(best.deaths <= 1);
});

test("a death only counts in its own level", () => {
  const player = whoMustDie().obeys();
  assert.equal(player.situation.deathsHere, 1);
  player.obeysUntil(isOver);
  assert.equal(player.situation.deathsHere, 0);
});
