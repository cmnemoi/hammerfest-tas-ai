import assert from "node:assert/strict";
import { test } from "node:test";

import { afterAFight, cluesAmong, nextStep } from "../coach.js";
import { Journey } from "../journey.js";
import { planRoutes } from "../routes.js";
import { completeStock, gameAt, levels } from "./games.js";

const game = { levels, stock: completeStock };
const wanted = { kinds: ["effects"], rarities: [5, 6] };

/** A player who answers the questions of the tool, in a real game that was recorded. */
class Player {
  constructor(journey = Journey.at(2, game), search = {}) {
    this.journey = journey;
    this.search = search;
  }

  get step() {
    return nextStep(this.journey.situation, { ...game, wanted, ...this.search });
  }

  tells(...events) {
    return new Player(events.reduce((journey, event) => journey.with(event), this.journey), this.search);
  }

  answers(clues) {
    return this.tells({ type: "sighting", sighting: clues });
  }

  sees(cell) {
    return this.tells({ type: "fall", cell });
  }

  whileTheToolSearches() {
    return new Player(this.journey, { isSearching: true });
  }

  whenTheSearchFinds(...states) {
    return new Player(this.journey).tells({ type: "found", states });
  }

  static whoSaw(level, letters) {
    const { sighting, falls } = gameAt(level);
    return falls.slice(0, letters).reduce((player, cell) => player.sees(cell), new Player(Journey.at(level, game)).answers(sighting));
  }
}

const settled = (level) => gameAt(level).afterEachFall[1];

test("at level 2 the tool asks one thing at a time, in the order of the game", () => {
  const { sighting, falls } = gameAt(2);
  let player = new Player();
  assert.deepEqual(player.step, { kind: "effect" });
  player = player.answers({ effect: sighting.effect });
  assert.deepEqual(player.step, { kind: "letter", number: 1 });
  player = player.sees(falls[0]);
  assert.deepEqual(player.step, { kind: "letterName" });
  player = player.answers({ letter: sighting.letter });
  assert.deepEqual(player.step, { kind: "points" });
  player = player.answers({ points: sighting.points });
  assert.deepEqual(player.step, { kind: "letter", number: 2 });
});

test("two letters and the objects are enough to go on", () => {
  assert.equal(Player.whoSaw(2, 2).step.kind, "kill");
});

test("without the objects, more letters are needed", () => {
  const unseen = { effect: null, letter: null, points: null };
  const { falls } = gameAt(2);
  const player = new Player().answers(unseen).sees(falls[0]).sees(falls[1]);
  assert.deepEqual(player.step, { kind: "letter", number: 3 });
});

test("nobody waits for the search to leave level 2", () => {
  const player = Player.whoSaw(2, 2).whileTheToolSearches();
  assert.equal(player.step.kind, "kill");
  assert.deepEqual(player.tells({ type: "death" }).step, { kind: "leave", bombs: 0, route: null });
});

test("several states left: the next level asks for its clues too", () => {
  const player = Player.whoSaw(2, 2).whenTheSearchFinds(settled(2), 12345, 67890);
  assert.deepEqual(player.tells({ type: "death" }, { type: "departure" }).step, { kind: "effect" });
});

test("the tool waits for its search when there is nothing else to ask", () => {
  const atLevel3 = Player.whoSaw(2, 2).tells({ type: "death" }, { type: "departure" }).answers(gameAt(3).sighting);
  const [first, second] = gameAt(3).falls;
  const player = atLevel3.sees(first).sees(second).whileTheToolSearches();
  assert.deepEqual(player.step, { kind: "wait" });
});

test("once the dice are found, the route tells how many bombs to explode", () => {
  const { step } = Player.whoSaw(2, 2).whenTheSearchFinds(settled(2)).tells({ type: "death" });
  assert.equal(step.kind, "leave");
  assert.equal(step.bombs, step.route.stages[0].bombs);
});

test("once the dice are found, the next levels ask no more names", () => {
  let player = Player.whoSaw(2, 2).whenTheSearchFinds(settled(2));
  player = player.tells({ type: "death" }, { type: "departure" });
  assert.ok(["letter", "kill", "promise"].includes(player.step.kind));
});

test("too late for a quick kill, the player waits for the letters", () => {
  const player = Player.whoSaw(2, 2).whenTheSearchFinds(settled(2)).tells({ type: "death" }, { type: "departure" }, { type: "late" });
  assert.equal(player.step.kind, "letter");
});

test("a wanted object is promised, then the player says if it came", () => {
  const arrived = leavesForAnObject(Player.whoSaw(2, 2).whenTheSearchFinds(settled(2)).tells({ type: "death" }));
  assert.equal(arrived.step.kind, "promise");
  assert.equal(arrived.tells({ type: "won" }).step.kind, "won");
  assert.notEqual(arrived.tells({ type: "won" }, { type: "onward" }).step.kind, "promise");
  assert.deepEqual(arrived.tells({ type: "denied" }).step, { kind: "effect" });
});

test("an object is promised even after a level without letters", () => {
  const quick = Player.whoSaw(2, 2).whenTheSearchFinds(settled(2)).tells({ type: "death" }, { type: "departure" }, { type: "death" });
  const arrived = leavesForAnObject(quick);
  assert.equal(arrived.step.kind, "promise");
});

test("nothing is promised while several states are left", () => {
  const clear = Player.whoSaw(2, 2).whenTheSearchFinds(settled(2)).tells({ type: "death" });
  const arrived = leavesForAnObject(clear);
  const unsure = new Player(Journey.at(2, game)).tells({ type: "found", states: [settled(2), 12345] }, ...arrived.journey.events.slice(-arrived.journey.events.length + clear.journey.events.length - 1));
  assert.notEqual(unsure.step.kind, "promise");
});

test("letters that fit nothing lose the dice", () => {
  const { falls } = gameAt(2);
  const player = Player.whoSaw(2, 2).whenTheSearchFinds(settled(2)).sees(falls[0]).sees(falls[0]).sees(falls[0]);
  assert.deepEqual(player.step, { kind: "lost" });
});

test("a search that finds nothing is lost too", () => {
  assert.deepEqual(new Player(Player.whoSaw(2, 2).journey, { hasFailed: true }).step, { kind: "lost" });
});

test("a player who lost count can say it, even during the search", () => {
  const player = Player.whoSaw(2, 2).whileTheToolSearches().tells({ type: "givenUp" });
  assert.deepEqual(player.step, { kind: "lost" });
});

test("what happens after the clues is not for the search", () => {
  const clues = Player.whoSaw(2, 2).journey.events;
  assert.deepEqual(cluesAmong([...clues, { type: "bomb" }, { type: "fall", cell: null }]), clues);
  assert.deepEqual(cluesAmong(clues), clues);
});

test("after level 6, it is over", () => {
  assert.deepEqual(new Player(Journey.at(7, game)).step, { kind: "over" });
});

test("a fight rolls the dice for its bombs, its landings, its letters and its deaths", () => {
  const kinds = afterAFight({ bombs: 2, landings: 1, letters: 1, deaths: 2 }).map(({ type }) => type);
  assert.deepEqual(kinds, ["bomb", "bomb", "landing", "fall", "death", "death"]);
});

/** Stays in the level until an object is within reach. */
function leavesForAnObject(player) {
  const here = planRoutes(player.journey.situation, { ...game, wanted }).find(({ stages }) => stages.length === 1);
  return player.tells(...Array(here.stages[0].bombs).fill({ type: "bomb" }), { type: "departure" });
}
