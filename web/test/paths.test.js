// The player's own pages use relative paths only, so web/dist works from any folder, from
// file:// and inside a desktop shell (ADR 0017): no src/href starting with "/".
"use strict";
const test = require("node:test");
const assert = require("node:assert");
const fs = require("node:fs");
const path = require("node:path");

const SRC = path.join(__dirname, "..", "src");

test("index.html and the scripts reference their files relatively", () => {
  const html = fs.readFileSync(path.join(SRC, "index.html"), "utf8");
  const refs = [...html.matchAll(/\s(?:src|href)="([^"]*)"/g)].map((m) => m[1]);
  assert.ok(refs.length >= 8, refs.join(" "));
  for (const ref of refs) {
    assert.ok(!ref.startsWith("/"), `absolute path in index.html: ${ref}`);
    assert.ok(/^(https:\/\/github\.com\/|\.\/|[a-z])/.test(ref), `unexpected reference: ${ref}`);
  }
  for (const file of ["app.js", "lib/engine.js"]) {
    const source = fs.readFileSync(path.join(SRC, file), "utf8");
    assert.ok(!/["'`]\/[a-z]/.test(source), `absolute path in ${file}`);
  }
});

test("the page loads only classic scripts (module scripts fail on file://)", () => {
  const html = fs.readFileSync(path.join(SRC, "index.html"), "utf8");
  assert.ok(!html.includes('type="module"'));
  assert.ok(html.includes("script-src 'self' 'wasm-unsafe-eval'"));
});
