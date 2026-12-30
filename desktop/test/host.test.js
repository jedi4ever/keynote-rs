// Keynote Viewer's host page (desktop/frontend/desktop.js, ADR 0018): decks the OS hands
// the app reach the framed player through its postMessage API, queued until it is ready.
"use strict";
const test = require("node:test");
const assert = require("node:assert");
const { createHost, deckBuffer, tauriApi, OPENED_EVENT } = require("../frontend/desktop.js");

function fakeTauri(docs) {
  const calls = [];
  const listeners = {};
  const files = new Map(docs.map((d) => [d.id, d.bytes]));
  let pending = docs.map(({ id, name }) => ({ id, name }));
  return {
    calls,
    listeners,
    grant(doc) {
      files.set(doc.id, doc.bytes);
      pending.push({ id: doc.id, name: doc.name });
    },
    core: {
      invoke(cmd, args) {
        calls.push([cmd, args]);
        if (cmd === "take_opened") {
          const out = pending;
          pending = [];
          return Promise.resolve(out);
        }
        if (cmd === "read_opened") return Promise.resolve(files.get(args.id));
        return Promise.resolve(null);
      },
    },
    event: {
      listen(name, fn) {
        listeners[name] = fn;
        return Promise.resolve(() => {});
      },
    },
  };
}

function fakeFrame() {
  return { posted: [], postMessage(message, origin, transfer) { this.posted.push({ message, origin, transfer }); } };
}

const reports = (tauri) => tauri.calls.filter(([cmd]) => cmd === "report").map(([, a]) => `${a.kind} ${a.detail}`);

test("decks wait for keynote:ready, then go to the player with the bytes transferred", async () => {
  const tauri = fakeTauri([{ id: 1, name: "talk.key", bytes: new Uint8Array([80, 75, 3, 4]).buffer }]);
  const frame = fakeFrame();
  const host = createHost(tauri, frame, "tauri://localhost");
  await host.pull();
  assert.strictEqual(frame.posted.length, 0, "not before ready");
  host.onMessage({ source: frame, data: { type: "keynote:ready", protocol: 1 } });
  assert.strictEqual(frame.posted.length, 1);
  const { message, origin, transfer } = frame.posted[0];
  assert.deepStrictEqual(Object.keys(message).sort(), ["bytes", "name", "type"]);
  assert.strictEqual(message.type, "keynote:open");
  assert.strictEqual(message.name, "talk.key");
  assert.strictEqual(message.bytes.byteLength, 4);
  assert.strictEqual(origin, "tauri://localhost");
  assert.deepStrictEqual(transfer, [message.bytes]);
});

test("the player's answers become reports; other windows are ignored", () => {
  const tauri = fakeTauri([]);
  const frame = fakeFrame();
  const host = createHost(tauri, frame, "*");
  host.onMessage({ source: {}, data: { type: "keynote:opened", slides: 9 } });
  host.onMessage({ source: frame, data: { type: "keynote:opened", slides: 6 } });
  host.onMessage({ source: frame, data: { type: "keynote:failed" } });
  assert.deepStrictEqual(reports(tauri), ["opened slides=6", "error the player could not open the deck"]);
});

test("start: ready is reported only when no deck was handed over at launch", async () => {
  const empty = fakeTauri([]);
  const frame = fakeFrame();
  const host = createHost(empty, frame, "*");
  const started = host.start();
  host.onMessage({ source: frame, data: { type: "keynote:ready", protocol: 1 } });
  await started;
  assert.deepStrictEqual(reports(empty), ["ready player listens, no deck given"]);

  const one = fakeTauri([{ id: 3, name: "a.key", bytes: new ArrayBuffer(2) }]);
  const frame2 = fakeFrame();
  const host2 = createHost(one, frame2, "*");
  const started2 = host2.start();
  host2.onMessage({ source: frame2, data: { type: "keynote:ready", protocol: 1 } });
  await started2;
  assert.deepStrictEqual(reports(one), [], "the opened report decides");
  assert.strictEqual(frame2.posted.length, 1);
});

test("a later open (menu, drop, macOS open event) pulls through the event", async () => {
  const tauri = fakeTauri([]);
  const frame = fakeFrame();
  const host = createHost(tauri, frame, "*");
  const started = host.start();
  host.onMessage({ source: frame, data: { type: "keynote:ready", protocol: 1 } });
  await started;
  tauri.grant({ id: 5, name: "dropped.key", bytes: new ArrayBuffer(3) });
  await tauri.listeners[OPENED_EVENT]();
  assert.strictEqual(frame.posted.length, 1);
  assert.strictEqual(frame.posted[0].message.name, "dropped.key");
});

test("IPC byte shapes become one ArrayBuffer", () => {
  assert.strictEqual(deckBuffer(new ArrayBuffer(4)).byteLength, 4);
  const view = new Uint8Array([1, 2, 3, 4, 5]).subarray(1, 3);
  assert.deepStrictEqual([...new Uint8Array(deckBuffer(view))], [2, 3]);
  assert.deepStrictEqual([...new Uint8Array(deckBuffer([7, 8]))], [7, 8]);
  assert.throws(() => deckBuffer("no"));
});

test("outside the app (a browser) there is no Tauri API", () => {
  assert.strictEqual(tauriApi({}), null);
  assert.strictEqual(tauriApi(undefined), null);
  assert.ok(tauriApi({ __TAURI__: { core: { invoke() {} }, event: { listen() {} } } }));
});
