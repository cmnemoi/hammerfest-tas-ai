import assert from "node:assert/strict";
import { test } from "node:test";

import { afterAFight, afterALetter } from "../site/domain/coach.js";
import { COSTS, ROLLS_TO_KILL } from "../site/domain/costs.js";
import { gameAt } from "./games.js";
import { CLUMSY, PRECISE, Player } from "./players.js";

const LAST_LEVEL = 7;
const start = () => gameAt(2).beforeTheEntry;
const isOver = ({ step }) => ["promise", "over"].includes(step.kind);
const whoKnowsTheDice = () => new Player(start(), PRECISE).obeysUntil(({ situation }) => situation.phase === "following");

const isPromisedEarly = (start) => {
  const { step, level } = new Player(start, PRECISE).obeysUntil(isOver);
  return step.kind === "promise" && level < LAST_LEVEL;
};
const startOfAPromise = Array.from({ length: 20 }, (_, index) => (index + 1) * 1_234_567).find(isPromisedEarly);

const askedInTheFirst = (count, player) =>
  Array.from({ length: count }, () => {
    const { kind } = player.step;
    player.obeys();
    return kind;
  });

test("at level 2 the tool only asks for the objects and the name of the letter", () => {
  assert.deepEqual(askedInTheFirst(5, new Player(start())), ["effect", "letterName", "points", "kill", "leave"]);
});

test("the enemy waits for the second letter, when the stars are over", () => {
  const player = new Player(start()).obeys().obeys().obeys();
  assert.ok(player.step.isAfterTheStars);
});

test("a player can choose to show where the first letters land", () => {
  assert.deepEqual(askedInTheFirst(6, new Player(start(), PRECISE)), ["effect", "letter", "letterName", "points", "letter", "kill"]);
});

test("the tool waits for its search when there is nothing else to ask", () => {
  const player = new Player(start(), PRECISE);
  for (let answers = 0; player.level === 2; answers++) player.obeys();
  for (let answers = 0; answers < 5; answers++) player.obeys();
  assert.deepEqual(player.step, { kind: "wait" });
});

test("a player who did not see the effect object kills, leaves, and starts at the next level", () => {
  const player = new Player(start()).sees({ effect: null });
  assert.equal(player.step.kind, "kill");
  player.obeys().obeys();
  assert.deepEqual([player.level, player.step.kind], [3, "effect"]);
});

test("once the dice are found, the route tells how many bombs to explode", () => {
  const player = new Player(startOfAPromise, PRECISE).obeysUntil(({ step }) => step.kind === "leave" && step.route);
  assert.equal(player.step.bombs, player.step.route.stages[0].bombs);
});

test("the landings only matter when the tool knows the dice", () => {
  const beforeTheSearch = new Player(start(), PRECISE).obeys().obeys().obeys().obeys().obeys();
  assert.ok(!beforeTheSearch.step.isExact);
  assert.ok(whoKnowsTheDice().step.isExact);
});

test("when the tool knows the dice, it never asks for a letter before the second one", () => {
  const player = whoKnowsTheDice().fights().leavesAfter(0);
  if (player.step.kind === "letter") assert.equal(player.step.number, 2);
  assert.equal(player.tells({ type: "late" }).step.kind, "letter");
});

test("when the tool is not sure, it asks for the objects before the places", () => {
  const player = whoKnowsTheDice().does("death").tells({ type: "lostCount" }).leavesAfter(0);
  assert.equal(player.step.kind, "effect");
});

test("a promise that is kept is won, and a promise that is not needs to know what came", () => {
  const promised = () => new Player(startOfAPromise, PRECISE).obeysUntil(isOver);
  assert.equal(promised().step.kind, "promise");
  assert.equal(promised().tells({ type: "won" }).step.kind, "won");
  assert.notEqual(promised().tells({ type: "won" }, { type: "onward" }).step.kind, "promise");
  assert.equal(promised().tells({ type: "denied" }).step.kind, "effect");
});

for (const seed of [1, 2, 3, 4, 5, 6]) {
  test(`a clumsy player is never stuck (game ${seed})`, () => {
    const player = new Player(seed * 7_654_321, CLUMSY).obeysUntil(isOver);
    assert.ok(isOver(player));
  });
}

test("what a careful player is promised appears", () => {
  const promises = Array.from({ length: 20 }, (_, index) => index + 1)
    .map((seed) => new Player(seed * 1_234_567).obeysUntil(isOver))
    .filter(({ step }) => step.kind === "promise");
  assert.ok(promises.length > 0);
  for (const { step, drawn } of promises) assert.ok([drawn.effect, drawn.points].includes(step.object.id));
});

test("a fight rolls the dice for its bombs, its landings, its letters and its deaths", () => {
  const kinds = (fight) => afterAFight(fight).map(({ type }) => type);
  assert.deepEqual(kinds({ bombs: 2, landings: 1, letters: 1, deaths: 2 }), ["bomb", "bomb", "landing", "fall", "death", "death"]);
  assert.deepEqual(kinds({ bombs: 1, letters: 0, deaths: 1 }), ["bomb", "someLandings", "death"]);
});

test("a frozen enemy is not expected to land on a platform", () => {
  assert.equal(COSTS.someLandings.chances.likeliest, 0);
  assert.equal(ROLLS_TO_KILL, COSTS.bomb.rolls + COSTS.death.rolls);
});

test("the letters that nobody asked about were not seen", () => {
  const cells = (number, falls) => afterALetter(number, 42, { falls }).map(({ cell }) => cell);
  assert.deepEqual(cells(2, []), [null, 42]);
  assert.deepEqual(cells(2, [7]), [42]);
});
