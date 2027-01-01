import assert from "node:assert/strict";
import { test } from "node:test";

import { durationInWords, stageInWords } from "../words.js";

test("a stage says what to do with the enemies, then how many bombs to explode", () => {
  const words = stageInWords({ level: 3, pace: "fast", bombs: 41 }, 1);
  assert.equal(words, "Niveau 3 : tue tout avant 8 s, puis fais exploser 41 bombes et sors.");
});

test("a clear level has nobody left to kill", () => {
  assert.equal(stageInWords({ level: 2, pace: "now", bombs: 1 }, 0), "Niveau 2 : fais exploser 1 bombe et sors.");
  assert.equal(stageInWords({ level: 2, pace: "now", bombs: 0 }, 0), "Niveau 2 : sors sans attendre.");
});

test("the bombs of a level with a ray need a warning", () => {
  const words = stageInWords({ level: 6, pace: "fast", bombs: 41 }, 2, { hasARay: true });
  assert.equal(words, "Niveau 6 : tue tout avant 8 s, puis fais exploser 41 bombes et sors. Ne traverse pas le rayon bleu.");
});

test("a duration is easy to read", () => {
  assert.equal(durationInWords(42), "42 s");
  assert.equal(durationInWords(125), "2 min 05");
  assert.equal(durationInWords(119.8), "2 min 00");
});
