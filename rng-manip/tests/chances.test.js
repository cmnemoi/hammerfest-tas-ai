import assert from "node:assert/strict";
import { test } from "node:test";

import { Chances } from "../site/domain/chances.js";

test("the likeliest value comes with its chance", () => {
  const chances = Chances.among([[7, 1], [3, 6], [7, 2], [5, 1]]);
  assert.equal(chances.likeliest, 3);
  assert.equal(chances.certainty, 0.6);
  assert.equal(chances.chanceOf(7), 0.3);
});

test("what we see makes some values more likely", () => {
  const chances = Chances.among([[1, 9], [2, 1]]).given((value) => (value === 2 ? 1 : 0.01));
  assert.equal(chances.likeliest, 2);
});

test("two counts that are not sure add up", () => {
  const coins = Chances.uniform(0, 1).plus(Chances.uniform(0, 1));
  assert.equal(coins.likeliest, 1);
  assert.equal(coins.certainty, 0.5);
});

test("nothing is left when nothing fits", () => {
  const impossible = Chances.certain(4).given(() => 0);
  assert.ok(impossible.isImpossible);
  assert.equal(impossible.likeliest, null);
  assert.equal(impossible.certainty, 0);
});

test("only the likeliest values stay when there are too many", () => {
  assert.deepEqual([...Chances.among([[1, 5], [2, 1], [3, 5]]).narrowedTo(2)], [[1, 0.5], [3, 0.5]]);
});
