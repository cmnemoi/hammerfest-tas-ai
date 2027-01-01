import assert from "node:assert/strict";
import { once } from "node:events";
import { request } from "node:http";
import { after, before, test } from "node:test";

import { serverWith } from "../server/server.js";

const PLAYER = "01234567-89ab-cdef-0123-456789abcdef";
const STRANGER = "fedcba98-7654-3210-fedc-ba9876543210";
const asked = [];
const server = serverWith({
  itemsOf: async (player) => {
    asked.push(player);
    if (player !== PLAYER) throw new Error("Eternalfest does not know them");
    return '{"items":{"0":3}}';
  },
});

before(() => once(server.listen(0, "127.0.0.1"), "listening"));
after(() => server.close());

/** `fetch` would clean the path before it sends it. */
async function get(path, { method = "GET", headers = {} } = {}) {
  const sent = request({ host: "127.0.0.1", port: server.address().port, path, method, headers, agent: false }).end();
  const [response] = await once(sent, "response");
  const parts = await response.toArray();
  return { status: response.statusCode, headers: response.headers, text: Buffer.concat(parts).toString() };
}

test("the page and its files come with their type", async () => {
  const page = await get("/");
  assert.equal(page.status, 200);
  assert.match(page.headers["content-type"], /^text\/html/);
  assert.match(page.text, /Coeff 5 à la demande/);
  assert.match((await get("/page/main.js")).headers["content-type"], /^text\/javascript/);
  assert.equal((await get("/pictures/bomb.webp")).headers["content-type"], "image/webp");
});

test("a file that did not change is not sent again", async () => {
  const { headers } = await get("/style.css");
  const again = await get("/style.css", { headers: { "If-Modified-Since": headers["last-modified"] } });
  assert.deepEqual([again.status, again.text], [304, ""]);
});

test("nothing outside of the page is served", async () => {
  for (const path of ["/../package.json", "/%2e%2e/package.json", "/..%2fserver/main.js", "/page", "/nowhere.js", "/%", "/%00"]) {
    assert.equal((await get(path)).status, 404, path);
  }
});

test("the server only reads", async () => {
  assert.equal((await get("/", { method: "POST" })).status, 405);
});

test("a profile comes from Eternalfest", async () => {
  const { status, text } = await get(`/profile/${PLAYER}`);
  assert.deepEqual([status, text], [200, '{"items":{"0":3}}']);
});

test("the page learns that Eternalfest did not answer", async () => {
  assert.equal((await get(`/profile/${STRANGER}`)).status, 502);
});

test("only the number of a player goes to Eternalfest", async () => {
  asked.length = 0;
  for (const path of ["/profile/", "/profile/someone", `/profile/${PLAYER}/other`, `/profile/${PLAYER}%2f..`]) assert.equal((await get(path)).status, 404, path);
  assert.deepEqual(asked, []);
});
