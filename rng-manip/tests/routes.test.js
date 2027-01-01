import assert from "node:assert/strict";
import { test } from "node:test";

import { ROLLS_TO_KILL } from "../site/domain/costs.js";
import { Dice, advanceBy } from "../site/domain/dice.js";
import { enterLevel } from "../site/domain/entry.js";
import { findRareEntries, planRoutes } from "../site/domain/routes.js";
import { completeStock, gameAt, levels } from "./games.js";

const BOMBS = 12;
const here = () => gameAt(2).afterEachFall.at(-1);
const onlyEffects = { kinds: ["effects"], rarities: [5, 6] };
const wanted = { kinds: ["effects", "points"], rarities: [5, 6] };
const plan = (situation = {}, missingQuests = []) =>
  planRoutes({ state: here(), level: 2, enemies: 1, ...situation }, { levels, stock: completeStock, wanted, missingQuests });

/** The dice, so many rolls before they give a wanted object. */
function before(rolls) {
  const { rolls: farther } = findRareEntries(advanceBy(here(), rolls), 5000, completeStock, wanted)[0];
  return advanceBy(here(), farther);
}
const starts = Array.from({ length: 40 }, (_, index) => advanceBy(here(), index * 1000));
const plansFromEverywhere = (situation, missingQuests) => starts.flatMap((state) => plan({ state, ...situation }, missingQuests));

const lastStageOf = ({ stages }) => stages.at(-1);
const rarityOf = (kind, id) => completeStock[kind].candidates.find((object) => object.id === id).rarity;
const isDrawnAfter = (state, rolls, { id }) => {
  const { effect, points } = enterLevel(new Dice(advanceBy(state, rolls)), levels[3], completeStock);
  return [effect, points].includes(id);
};
const enteredAfter = (rolls) => enterLevel(new Dice(advanceBy(here(), rolls)), levels[3], completeStock);

test("rare entries give the object that they promise", () => {
  const entries = findRareEntries(here(), 5000, completeStock, onlyEffects);
  assert.ok(entries.length > 0);
  for (const { rolls, object } of entries) {
    assert.equal(enteredAfter(rolls).effect, object.id);
    assert.ok([5, 6].includes(rarityOf("effects", object.id)));
  }
});

test("no rare entry is forgotten", () => {
  const promised = findRareEntries(here(), 3000, completeStock, onlyEffects).map(({ rolls }) => rolls);
  const entered = Array.from({ length: 3000 }, (_, rolls) => rolls).filter((rolls) =>
    wanted.rarities.includes(rarityOf("effects", enteredAfter(rolls).effect)),
  );
  assert.deepEqual(promised, entered);
});

test("objects that give points can be wanted too", () => {
  const onlyPoints = { kinds: ["points"], rarities: [5, 6] };
  const [first] = findRareEntries(here(), 9000, completeStock, onlyPoints);
  assert.equal(enteredAfter(first.rolls).points, first.object.id);
});

test("the object that needs the fewest levels comes first, then the one with the shortest fireball", () => {
  const routes = plan({ state: before(ROLLS_TO_KILL + BOMBS) });
  const levelsToCross = routes.map(({ stages }) => stages.length);
  assert.deepEqual(levelsToCross, levelsToCross.toSorted((one, other) => one - other));
  const dangers = routes.filter(({ stages }) => stages.length === levelsToCross[0]).map(({ secondsWithTheFireball }) => secondsWithTheFireball);
  assert.deepEqual(dangers, dangers.toSorted((one, other) => one - other));
});

test("nobody has to dodge the fireball for more than 25 seconds", () => {
  for (const { secondsWithTheFireball } of plansFromEverywhere()) assert.ok(secondsWithTheFireball <= 25);
});

test("a player with one bomb at once explodes fewer of them before the fireball", () => {
  const withoutTheSecondBomb = [0];
  const longAfterTheEntry = { secondsInTheLevel: 30 };
  const mostCalm = (routes) => Math.max(...routes.filter(({ isCalm }) => isCalm).map(({ stages }) => stages[0].bombs));
  assert.ok(mostCalm(plansFromEverywhere(longAfterTheEntry, withoutTheSecondBomb)) < mostCalm(plansFromEverywhere(longAfterTheEntry)));
});

test("nobody has to count more than 20 bombs exactly", () => {
  const bombsToCount = plansFromEverywhere().flatMap(({ stages }) => stages.map(({ bombs }) => bombs));
  assert.ok(Math.max(...bombsToCount) <= 20);
});

test("when the fireball is already there, nothing that stays in the level is calm", () => {
  const stays = plan({ state: before(ROLLS_TO_KILL + BOMBS), secondsInTheLevel: 70 }).filter(({ stages }) => stages.length === 1);
  assert.ok(stays.length > 0);
  assert.ok(stays.every(({ isCalm }) => !isCalm));
});

test("a route that stays in the level counts each roll until the object", () => {
  const state = before(ROLLS_TO_KILL + BOMBS);
  const stays = plan({ state }).find(({ stages }) => stages.length === 1);
  assert.ok(isDrawnAfter(state, ROLLS_TO_KILL + lastStageOf(stays).bombs, stays.object));
});

test("a level that is already clear needs no more rolls for its enemies", () => {
  const state = before(BOMBS);
  const stays = plan({ state, enemies: 0 }).find(({ stages }) => stages.length === 1);
  assert.ok(isDrawnAfter(state, lastStageOf(stays).bombs, stays.object));
});

test("from level 6, the object can only appear in the next level", () => {
  const routes = plan({ state: before(2 * ROLLS_TO_KILL + BOMBS), level: 6, enemies: 2 });
  assert.ok(routes.length > 0);
  for (const { stages } of routes) assert.deepEqual(stages.map(({ level }) => level), [6]);
});

test("level 7 is too late", () => {
  assert.deepEqual(plan({ level: 7, hasJustArrived: true }), []);
});

test("a route keeps rolls to spare for what nobody can count exactly", () => {
  const passesTheStars = plansFromEverywhere().filter(({ stages }) => stages.at(-1).pace === "stars");
  assert.ok(passesTheStars.length > 0);
  for (const route of passesTheStars) assert.ok(lastStageOf(route).bombs >= 10);
});

test("when we arrive in a level, its stars are still to come", () => {
  const routes = plansFromEverywhere({ hasJustArrived: true, canHurry: true });
  assert.ok(routes.length > 0);
  assert.ok(routes.every(({ stages }) => ["fast", "stars"].includes(stages[0].pace)));
});

test("an enemy that died before the stars is not killed again", () => {
  const state = before(ROLLS_TO_KILL + BOMBS);
  const withTheLastOne = plan({ state, level: 4, enemies: 1, hasJustArrived: true, canHurry: true }).find(({ stages }) => stages.length === 1);
  assert.ok(isDrawnAfter(state, ROLLS_TO_KILL + lastStageOf(withTheLastOne).bombs, withTheLastOne.object));
});

test("too late to kill before the stars, the route goes through them", () => {
  const routes = plansFromEverywhere({ hasJustArrived: true, level: 3 });
  assert.ok(routes.length > 0);
  for (const { stages } of routes) assert.equal(stages[0].pace, "stars");
});

test("nobody has to kill two enemies before the stars", () => {
  for (const level of [2, 3, 4, 5, 6]) {
    const isFastWithTwo = ({ level: crossed, pace }) => pace === "fast" && levels[crossed].enemies > 1;
    const routes = plansFromEverywhere({ hasJustArrived: true, canHurry: true, level, enemies: levels[level].enemies });
    assert.ok(!routes.some(({ stages }) => stages.some(isFastWithTwo)));
  }
});

test("nobody hurries in two levels in a row", () => {
  for (const { stages } of plansFromEverywhere({ hasJustArrived: true, canHurry: true, level: 3 })) {
    assert.ok(!stages.some(({ pace }, index) => pace === "fast" && stages[index + 1]?.pace === "fast"));
  }
});

test("nothing wanted gives no route", () => {
  const nothing = { kinds: [], rarities: [5] };
  const routes = planRoutes({ state: here(), level: 2, enemies: 1 }, { levels, stock: completeStock, wanted: nothing });
  assert.deepEqual(routes, []);
});
