// The player's URL parameters, remote fetch, postMessage shapes and embed script
// (ADR 0017). Run: node --test web/test/ (make test-web).
"use strict";
const test = require("node:test");
const assert = require("node:assert");
const params = require("../src/lib/params.js");
const messages = require("../src/lib/messages.js");
const remote = require("../src/lib/remote.js");
const embed = require("../src/embed.js");

test("src must be an absolute https URL without credentials", () => {
  assert.deepStrictEqual(params.checkSource("https://example.com/a b.key"), { error: "src contains spaces or control characters" });
  assert.strictEqual(params.checkSource("https://example.com/talk.key").url, "https://example.com/talk.key");
  for (const bad of ["http://example.com/a.key", "javascript:alert(1)", "data:,x", "blob:https://x/1", "file:///etc/passwd"]) {
    assert.match(params.checkSource(bad).error, /https/, bad);
  }
  assert.match(params.checkSource("https://user:pw@example.com/a.key").error, /user name/);
  assert.match(params.checkSource("/relative.key").error, /absolute/);
  assert.match(params.checkSource(`https://example.com/${"a".repeat(2100)}`).error, /longer/);
});

test("parameters: bad values are dropped with a note", () => {
  const ok = params.playerParams("?src=https%3A%2F%2Fexample.com%2Ft.key&slide=3&embed=1&other=x");
  assert.deepStrictEqual(ok, { src: "https://example.com/t.key", slide: 3, embed: true, problems: [] });
  const bad = params.playerParams("?src=http%3A%2F%2Fexample.com%2Ft.key&slide=0");
  assert.strictEqual(bad.src, null);
  assert.strictEqual(bad.slide, null);
  assert.strictEqual(bad.problems.length, 2);
  assert.strictEqual(params.playerParams("").embed, false);
  assert.strictEqual(params.nameFromUrl("https://x.example/decks/My%20Talk.key?x=1"), "My Talk.key");
  assert.strictEqual(params.nameFromUrl("https://x.example/"), "deck.key");
});

test("open messages are checked exactly", () => {
  const bytes = new ArrayBuffer(4);
  assert.deepStrictEqual(messages.openRequest({ type: "keynote:open", name: "t.key", bytes }), { name: "t.key", bytes });
  assert.strictEqual(messages.openRequest({ type: "keynote:open", name: "t.key", bytes, extra: 1 }), null);
  assert.strictEqual(messages.openRequest({ type: "keynote:open", name: "../t.key", bytes }), null);
  assert.strictEqual(messages.openRequest({ type: "keynote:open", name: "t.key", bytes: new ArrayBuffer(0) }), null);
  assert.strictEqual(messages.openRequest({ type: "keynote:open", name: "t.key", bytes: "abcd" }), null);
  assert.strictEqual(messages.openRequest({ type: "keynote:open", name: "t.key", bytes }, 3), null, "over the cap");
  assert.deepStrictEqual(messages.openedMessage(6), { type: "keynote:opened", slides: 6 });
  assert.deepStrictEqual(messages.readyMessage(), { type: "keynote:ready", protocol: 1 });
});

function response(chunks, headers) {
  let index = 0;
  return {
    ok: true, status: 200, headers: { get: (name) => (headers || {})[name] || null },
    body: { getReader: () => ({ read: async () => (index < chunks.length ? { done: false, value: chunks[index++] } : { done: true }), cancel: async () => {} }) },
  };
}

test("fetches without credentials or referrer, within the cap", async () => {
  let seen = null;
  const fetch = async (url, init) => { seen = init; return response([new Uint8Array([1, 2]), new Uint8Array([3])]); };
  const file = await remote.fetchRemote("https://example.com/t.key", { fetch });
  assert.deepStrictEqual([...file.bytes], [1, 2, 3]);
  assert.strictEqual(file.name, "t.key");
  assert.strictEqual(seen.credentials, "omit");
  assert.strictEqual(seen.referrerPolicy, "no-referrer");
  assert.strictEqual(seen.mode, "cors");
  const big = async () => response([new Uint8Array(5)], { "content-length": "999" });
  await assert.rejects(remote.fetchRemote("https://example.com/t.key", { fetch: big, cap: 10 }), /over the limit/);
  const stream = async () => response([new Uint8Array(6), new Uint8Array(6)]);
  await assert.rejects(remote.fetchRemote("https://example.com/t.key", { fetch: stream, cap: 10 }), /over the limit/);
  const cors = async () => { throw new TypeError("Failed to fetch"); };
  await assert.rejects(remote.fetchRemote("https://example.com/t.key", { fetch: cors }), /Access-Control-Allow-Origin/);
});

test("embed script: player URLs, heights and the sandbox", () => {
  const url = embed.playerUrl("https://p.example/keynote/", { src: "https://d.example/t.key", slide: "4" });
  assert.strictEqual(url, "https://p.example/keynote/?embed=1&src=https%3A%2F%2Fd.example%2Ft.key&slide=4");
  assert.strictEqual(embed.playerUrl("https://p.example/", { src: "http://d.example/t.key", slide: "x" }), "https://p.example/?embed=1");
  assert.strictEqual(embed.httpsUrl("t.key", "https://host.example/a/"), "https://host.example/a/t.key");
  assert.strictEqual(embed.frameHeight("50"), 540);
  assert.strictEqual(embed.frameHeight("700"), 700);
  assert.deepStrictEqual(embed.SANDBOX.split(" ").sort(), ["allow-downloads", "allow-popups", "allow-popups-to-escape-sandbox", "allow-same-origin", "allow-scripts"]);
});
