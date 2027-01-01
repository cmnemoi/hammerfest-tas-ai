import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";
import { test } from "node:test";

const SITE = new URL("../site/", import.meta.url);
/** What each part may import, besides itself. Only `page/main.js` puts everything together. */
const MAY_IMPORT = { domain: [], application: ["domain"], adapters: ["application", "domain"], page: ["application", "domain"] };
const OF_A_BROWSER = /\b(document|window|localStorage|fetch|navigator|Worker)\b/;

const filesOf = (part) => readdirSync(new URL(`${part}/`, SITE)).filter((name) => name.endsWith(".js")).map((name) => ({ name, text: readFileSync(new URL(`${part}/${name}`, SITE), "utf8") }));
const withoutComments = (text) => text.replace(/\/\*[\s\S]*?\*\/|\/\/.*/g, "");
const partsImportedBy = (text) => [...text.matchAll(/from "\.\.\/(\w+)\//g)].map(([, part]) => part);

for (const [part, allowed] of Object.entries(MAY_IMPORT)) {
  test(`${part} only depends on ${allowed.join(" and ") || "itself"}`, () => {
    for (const { name, text } of filesOf(part).filter(({ name: file }) => file !== "main.js")) {
      for (const imported of partsImportedBy(text)) assert.ok(allowed.includes(imported), `${part}/${name} imports ${imported}`);
    }
  });
}

test("the rules of the game and the guide know nothing of a browser", () => {
  for (const part of ["domain", "application"]) {
    for (const { name, text } of filesOf(part).filter(({ name: file }) => file !== "catalogue.js")) {
      assert.doesNotMatch(withoutComments(text), OF_A_BROWSER, `${part}/${name}`);
    }
  }
});
