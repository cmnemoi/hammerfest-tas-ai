import assert from "node:assert/strict";
import { test } from "node:test";

import catalogue from "../site/domain/catalogue.js";
import { itemsIn, playerIn } from "../site/application/profile.js";
import { familiesWithout, hasASecondBomb, livesAtTheStart, questsMissingWith } from "../site/domain/quests.js";
import { Stock } from "../site/domain/stock.js";

const EVERY_QUEST = catalogue.quests.map(({ id }) => id);
const questCalled = (title) => catalogue.quests.find((quest) => quest.title === title).id;
const CONSTELLATIONS = questCalled("Les constellations");
const ARMAGEDDON = questCalled("Armageddon");
const FIRST_STEPS = questCalled("Premiers pas");
const SAGITTARIUS = 40;

const enoughForEverything = () => Object.fromEntries(catalogue.quests.flatMap(({ needs }) => Object.entries(needs)).map(([item]) => [item, 999]));
const canDraw = (missingQuests, id) => Stock.without(missingQuests).effects.placesOf(id) !== null;

test("a player who did every quest draws from 32 families of objects ", () => {
  const families = [...familiesWithout([])].filter((family) => family < 100 || family >= 1000);
  assert.equal(families.length, 32);
});

test("a new player only draws from the families that the game starts with", () => {
  assert.deepEqual([...familiesWithout(EVERY_QUEST)].sort((one, other) => one - other), catalogue.first_families);
});

test("the objects of a quest come with it", () => {
  const [family] = catalogue.quests.find(({ id }) => id === ARMAGEDDON).gives;
  const { id } = catalogue.effects.find((object) => object.family === family);
  assert.ok(canDraw([], id));
  assert.ok(!canDraw([ARMAGEDDON], id));
});

test("the signs of the zodiac stay in the draw until their quest is done", () => {
  assert.ok(!canDraw([], SAGITTARIUS));
  assert.ok(canDraw([CONSTELLATIONS], SAGITTARIUS));
});

test("the constellations give the second bomb", () => {
  assert.ok(hasASecondBomb([]));
  assert.ok(!hasASecondBomb([CONSTELLATIONS]));
});

test("Igor starts with one life, and five quests give one more each", () => {
  assert.equal(livesAtTheStart(EVERY_QUEST), 1);
  assert.equal(livesAtTheStart([FIRST_STEPS]), 5);
  assert.equal(livesAtTheStart([]), 6);
});

test("a quest is done when each of its items was picked up often enough", () => {
  assert.deepEqual(questsMissingWith(enoughForEverything()), []);
  assert.deepEqual(questsMissingWith({}), EVERY_QUEST);
  const withoutSagittarius = { ...enoughForEverything(), [SAGITTARIUS]: 0 };
  assert.ok(questsMissingWith(withoutSagittarius).includes(CONSTELLATIONS));
});

test("the page of a player, copied or saved, tells their items", () => {
  const page = `<ol class="items"><li><img class="" src="/assets/items/0.png" alt="0"><span class="item-count">11k</span><!----></li>
    <li><!----><span class="unknown-item">?</span></li><li><img alt="103" src="x/103.png"><span>7</span></li></ol>`;
  assert.deepEqual(itemsIn(page), { 0: 11000, 103: 7 });
});

test("the source of the page and the API tell the exact counts", () => {
  assert.deepEqual(itemsIn('<script>{"x":{"items":{"0":11595,"3":2},"best_runs":{}}}</script>'), { 0: 11595, 3: 2 });
  assert.deepEqual(itemsIn('{"items":{},"best_runs":{}}'), {});
});

test("anything else tells no item", () => {
  for (const text of ["", "bonjour", "<p>12</p>", '<img alt="Igor"> 3']) assert.equal(itemsIn(text), null);
});

test("the link of a profile names its player", () => {
  const player = "01234567-89ab-cdef-0123-456789abcdef";
  assert.equal(playerIn(`https://eternalfest.net/en-US/users/${player}?x=1`), player);
  assert.equal(playerIn("https://eternalfest.net/games"), null);
});
