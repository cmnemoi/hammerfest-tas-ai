import assert from "node:assert/strict";
import { test } from "node:test";

import { Guide } from "../site/application/guide.js";
import { ProfileReader } from "../site/application/profile_reader.js";
import catalogue from "../site/domain/catalogue.js";
import { levelsOf } from "../site/domain/level.js";
import { livesAtTheStart } from "../site/domain/quests.js";

const levels = levelsOf(catalogue);
const PLAYER = "01234567-89ab-cdef-0123-456789abcdef";
const FIRST_STEPS = catalogue.quests.find(({ title }) => title === "Premiers pas").id;
const MOST_CLUES = 6;

/** A player in front of the tool, without a browser: the memory, the search and the server are in this process. */
class Table {
  saved = null;
  heard = [];
  orders = [];
  profiles = {};

  constructor() {
    this.sitDown();
  }

  /** Again when the page was closed. */
  sitDown() {
    const memory = { read: () => structuredClone(this.saved), write: (game) => { this.saved = structuredClone(game); } };
    const searchForTheDice = (request, { tellProgress }) => new Promise((resolve) => this.orders.push({ request, tellProgress, resolve }));
    this.guide = new Guide({ levels, memory, searchForTheDice });
    this.reader = new ProfileReader({ guide: this.guide, profiles: { itemsOf: async (player) => this.profiles[player] ?? null } });
    this.guide.resume();
    this.guide.listen({ stepChanged: () => this.heard.push("step"), learned: () => this.heard.push("learned"), searchMoved: (progress) => this.heard.push(progress) });
    return this;
  }

  withQuests(missingQuests = []) {
    this.guide.chooseQuests(missingQuests);
    return this;
  }

  starts() {
    this.guide.start();
    return this;
  }

  sees(...sightings) {
    for (const sighting of sightings) this.guide.answer("vu", { type: "sighting", sighting });
    return this;
  }

  /** Answers what the tool asks until it has enough clues to search. */
  givesClues() {
    const answers = {
      effect: () => ({ type: "sighting", sighting: { effect: this.guide.stock.effects.candidates[0].id } }),
      points: () => ({ type: "sighting", sighting: { points: this.guide.stock.points.candidates[0].id } }),
      letterName: () => ({ type: "sighting", sighting: { letter: "C" } }),
      letter: () => ({ type: "fall", cell: levels[this.guide.situation.level].places[0] }),
    };
    for (let asked = 0; asked < MOST_CLUES && this.orders.length === 0; asked++) this.guide.answer("vu", answers[this.guide.step.kind]());
    assert.equal(this.orders.length, 1);
    return this;
  }

  async theSearchFinds(states, order = this.orders.at(-1)) {
    order.resolve(states.map((state) => [state, 1]));
    await new Promise(setImmediate);
  }
}

test("nobody starts without their quests", () => {
  const table = new Table().starts();
  assert.equal(table.guide.step.kind, "start");
  assert.notEqual(table.withQuests().starts().guide.step.kind, "start");
});

test("by default, the player can lose all the lives that their quests give", () => {
  assert.equal(new Table().withQuests().guide.livesToLose, 6);
  assert.equal(new Table().withQuests([FIRST_STEPS]).guide.livesToLose, 5);
});

test("the player can keep some lives, until their quests change", () => {
  const { guide } = new Table().withQuests();
  guide.choose({ livesToLose: 2 });
  assert.equal(guide.livesToLose, 2);
  guide.chooseQuests([FIRST_STEPS]);
  assert.equal(guide.livesToLose, livesAtTheStart([FIRST_STEPS]));
});

test("the choices stay for the next game, but not the answers", () => {
  const { guide } = new Table().withQuests([FIRST_STEPS]).starts().sees({ effect: null });
  guide.choose({ kinds: "effects" });
  guide.startAgain();
  assert.equal(guide.hasStarted, false);
  assert.equal(guide.lastAnswer, null);
  assert.deepEqual([guide.kinds, guide.missingQuests], ["effects", [FIRST_STEPS]]);
});

test("the game goes on when the page opens again", () => {
  const table = new Table().withQuests().starts().sees({ effect: null });
  const { step } = table.guide;
  assert.deepEqual(table.sitDown().guide.step, step);
});

test("only the quests stay from a game that an older tool saved", () => {
  const table = new Table();
  table.saved = { version: 1, hasStarted: true, answers: [{ noted: "?", events: [{ type: "forgotten" }] }], missingQuests: [FIRST_STEPS], livesToLose: 3 };
  const { guide } = table.sitDown();
  assert.equal(guide.hasStarted, false);
  assert.deepEqual(guide.missingQuests, [FIRST_STEPS]);
  assert.equal(guide.livesToLose, 5);
});

test("to go back takes the last answer away, then leaves the game", () => {
  const { guide } = new Table().withQuests().starts().sees({ effect: null });
  guide.goBack();
  assert.equal(guide.lastAnswer, null);
  assert.ok(guide.hasStarted);
  guide.goBack();
  assert.ok(!guide.hasStarted);
});

test("the search starts once with the clues, and tells its progress", () => {
  const table = new Table().withQuests().starts().givesClues();
  const [order] = table.orders;
  table.guide.tellASurprise("immobile", { type: "boredom" });
  assert.equal(table.orders.length, 1);
  order.tellProgress(0.5);
  assert.equal(table.guide.progress, 0.5);
  assert.ok(table.heard.includes(0.5));
});

test("the end of a search is only news for the game that asked for it", async () => {
  const table = new Table().withQuests().starts().givesClues();
  const [order] = table.orders;
  table.guide.startAgain();
  table.heard = [];
  await table.theSearchFinds([1234], order);
  assert.deepEqual(table.heard, []);

  const other = new Table().withQuests().starts().givesClues();
  await other.theSearchFinds([1234]);
  assert.equal(other.heard.at(-1), "learned");
  assert.equal(other.guide.progress, null);
});

test("a link is enough when the server can follow it", async () => {
  const table = new Table();
  table.profiles[PLAYER] = { 103: 1 };
  await table.reader.read(`https://eternalfest.net/users/${PLAYER}`);
  assert.ok(table.guide.knowsTheQuests);
  assert.ok(!table.guide.missingQuests.includes(FIRST_STEPS));
  assert.equal(table.reader.trouble, null);
});

test("a link that nobody can follow, and a text that is not a profile, are two troubles", async () => {
  const { reader, guide } = new Table();
  await reader.read(`https://eternalfest.net/users/${PLAYER}`);
  assert.deepEqual(reader.trouble, { player: PLAYER });
  await reader.read("bonjour");
  assert.deepEqual(reader.trouble, { player: null });
  assert.ok(!guide.knowsTheQuests);
});
