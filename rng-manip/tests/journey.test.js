import assert from "node:assert/strict";
import { test } from "node:test";

import { Dice } from "../site/domain/dice.js";
import { enterLevel } from "../site/domain/entry.js";
import { Journey } from "../site/domain/journey.js";
import { completeStock, gameAt, levels } from "./games.js";
import { CLUMSY, PRECISE, Player } from "./players.js";

const game = { levels, stock: completeStock, asksForPlaces: true };
const start = () => gameAt(2).beforeTheEntry;
const whoKnowsTheDice = (habits) => new Player(start(), { ...PRECISE, ...habits }).obeysUntil(({ situation }) => situation.phase === "following");

test("before the search, nothing is known of the dice", () => {
  const { situation } = Journey.at(2, game);
  assert.equal(situation.phase, "searching");
  assert.equal(situation.state, null);
});

test("the objects and two letters find the dice", () => {
  const player = whoKnowsTheDice();
  assert.equal(player.situation.state, player.state);
  assert.ok(player.situation.isSure);
});

test("the objects and the names of the letters of two levels find the dice, without any place", () => {
  const player = new Player(start()).obeysUntil(({ situation }) => situation.phase === "arrived");
  assert.equal(player.level, 3);
  assert.ok(player.situation.arrivals.some(({ state }) => state === player.stateAfterTheEntry));
});

test("bombs that a player forgot in level 2 do not hide the dice", () => {
  const player = new Player(start(), CLUMSY).obeysUntil(({ situation }) => situation.phase === "arrived");
  assert.ok(player.situation.arrivals.some(({ state }) => state === player.stateAfterTheEntry));
});

test("two enemies killed by one bomb make the next level useless, and we start again after it", () => {
  const player = whoKnowsTheDice().fights().tells({ type: "doubleKill" }).leavesAfter(0);
  assert.equal(player.step.kind, "kill");
  player.leavesAfter(0);
  assert.equal(player.step.kind, "effect");
  assert.equal(player.situation.before, null);
});

test("each bomb, landing and death moves the dice", () => {
  const player = whoKnowsTheDice().does("bomb").does("bomb").does("landing").does("death");
  assert.equal(player.situation.state, player.state);
  assert.equal(player.situation.enemies, 0);
});

test("when we leave a level, we know what appears in the next one", () => {
  const player = whoKnowsTheDice().fights().leavesAfter(3);
  assert.equal(player.situation.level, 3);
  assert.equal(player.situation.phase, "arrived");
  assert.deepEqual(player.situation.expected, player.drawn);
  assert.equal(player.situation.enemies, levels[3].enemies);
});

test("what we see in the next level corrects what we counted", () => {
  const player = whoKnowsTheDice().does("bomb").rolls("bomb").rolls("bomb").does("death").leavesAfter(0);
  player.sees(player.drawn);
  assert.equal(player.situation.state, player.state);
  assert.ok(player.situation.isSure);
});

test("a letter finds the dice again after a bomb that nobody counted", () => {
  const player = whoKnowsTheDice().does("bomb").rolls("bomb").seesTheLetter(3).seesTheLetter(4).seesTheLetter(5);
  assert.equal(player.situation.state, player.state);
});

test("a click beside each letter does not lose the dice", () => {
  const player = whoKnowsTheDice(CLUMSY).fights().leavesAfter(0);
  player.sees(player.drawn);
  assert.equal(player.situation.state, player.state);
});

test("the letters of a level tell the dice after its stars", () => {
  const player = whoKnowsTheDice().fights().leavesAfter(0).seesTheLetter(2);
  assert.equal(player.situation.phase, "following");
  assert.equal(player.situation.state, player.state);
});

test("bombs that explode before the stars are not forgotten", () => {
  const player = whoKnowsTheDice().fights().leavesAfter(0).fights().leavesAfter(2);
  assert.deepEqual(player.situation.expected, player.drawn);
});

test("a player who lost count is found again in the next level", () => {
  const player = whoKnowsTheDice().does("death").rolls("death").tells({ type: "lostCount" });
  assert.ok(!player.situation.isSure);
  player.leavesAfter(0);
  assert.ok(!player.situation.isSure);
  assert.equal(player.sees(player.drawn).situation.state, player.state);
});

test("enemies that die before the letters leave the level clear, and the next one finds the dice", () => {
  const player = whoKnowsTheDice().fights().leavesAfter(0).rolls("death").tells({ type: "clearedEarly" });
  assert.equal(player.situation.enemies, 0);
  player.leavesAfter(0);
  assert.equal(player.sees(player.drawn).situation.state, player.state);
});

test("objects that nothing explains start a new search in the level where we are", () => {
  const elsewhere = enterLevel(new Dice(12345), levels[3], completeStock);
  const player = whoKnowsTheDice().fights().leavesAfter(0).sees(elsewhere);
  assert.equal(player.situation.phase, "searching");
  assert.equal(player.situation.request, null);
  assert.deepEqual(player.situation.sighting, elsewhere);
  const [first, second] = gameAt(3).falls;
  player.tells({ type: "fall", cell: first }, { type: "fall", cell: second });
  assert.equal(player.situation.request.level, 3);
});

test("without the effect object, the search starts at the next level", () => {
  const player = new Player(start(), PRECISE).sees({ effect: null }).fights().leavesAfter(0);
  assert.equal(player.situation.phase, "searching");
  assert.equal(player.situation.level, 3);
  assert.deepEqual(player.situation.asked, []);
});

test("the time in a level comes from its letters, its bombs and its fights", () => {
  const atTheSecondLetter = whoKnowsTheDice();
  assert.equal(atTheSecondLetter.situation.secondsInTheLevel, 20);
  assert.ok(atTheSecondLetter.does("bomb").situation.secondsInTheLevel > 20);
  assert.ok(atTheSecondLetter.does("death").situation.secondsInTheLevel > 25);
  assert.equal(atTheSecondLetter.leavesAfter(0).situation.secondsInTheLevel, 0);
});

test("clues can come one by one, and the tool remembers what it asked", () => {
  const { situation } = Journey.at(2, game)
    .with({ type: "sighting", sighting: { effect: 7 } })
    .with({ type: "sighting", sighting: { letter: null } });
  assert.deepEqual(situation.sighting, { letter: null, effect: 7, points: null });
  assert.deepEqual(situation.asked, ["effect", "letter"]);
});

test("once something has appeared in a level, it is too late for a quick kill", () => {
  const arrived = () => whoKnowsTheDice().fights().leavesAfter(0);
  assert.ok(!arrived().situation.isLate);
  assert.ok(arrived().sees({ effect: null }).situation.isLate);
  assert.ok(arrived().seesTheLetter(2).situation.isLate);
  assert.ok(arrived().tells({ type: "late" }).situation.isLate);
});

test("a promise that is not kept needs new clues", () => {
  const arrived = whoKnowsTheDice().fights().leavesAfter(0);
  assert.ok(arrived.situation.isSure);
  assert.ok(!arrived.tells({ type: "denied" }).situation.isSure);
});
