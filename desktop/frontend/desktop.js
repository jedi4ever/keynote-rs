/* Keynote Viewer's host page (ADR 0018, docs/desktop.md). The desktop app's window shows
   desktop.html, which frames the web player (index.html, unchanged) and hands it the decks
   the OS gave the app through the player's own postMessage API (docs/embedding.md):
   {type: "keynote:open", name, bytes} once the player said keynote:ready. Decks come from
   Rust through two commands (take_opened lists, read_opened returns zip bytes once); the
   player's answers are reported back (logged; they end a launch test). Opened in a plain
   browser, the page is just the player in a frame. */
(function (root, factory) {
  const api = factory();
  if (typeof module === "object" && module.exports) module.exports = api;
  else root.KeynoteDesktop = api;
})(this, function () {
  "use strict";
  /** The event Rust emits when it granted new decks (menu, drop, macOS open event). */
  const OPENED_EVENT = "keynote-desktop-opened";
  const PLAYER = "index.html";

  /** The Tauri API when the page runs in the desktop app, else null. */
  function tauriApi(win) {
    const api = win && win.__TAURI__;
    return api && api.core && typeof api.core.invoke === "function" && api.event ? api : null;
  }

  /** A deck's bytes from the IPC (ArrayBuffer, a typed array or a number array) as one
   * ArrayBuffer of exactly those bytes, as the player's keynote:open wants. */
  function deckBuffer(data) {
    if (data instanceof ArrayBuffer) return data;
    if (ArrayBuffer.isView(data)) return data.buffer.slice(data.byteOffset, data.byteOffset + data.byteLength);
    if (Array.isArray(data)) return Uint8Array.from(data).buffer;
    throw new Error("read_opened returned no bytes");
  }

  const message = (error) => String((error && error.message) || error);

  /**
   * The host for one player frame. `tauri`: the Tauri API; `frame`: the player's window;
   * `origin`: the target origin for postMessage; `onError(text)`: shows a problem.
   */
  function createHost(tauri, frame, origin, onError = () => {}) {
    let ready = false;
    let markReady = () => {};
    const playerReady = new Promise((resolve) => { markReady = resolve; });
    const queue = [];
    let handedOver = 0;

    const report = (kind, detail) => tauri.core.invoke("report", { kind, detail }).catch(() => {});
    const send = (deck) => {
      handedOver += 1;
      frame.postMessage({ type: "keynote:open", name: deck.name, bytes: deck.bytes }, origin, [deck.bytes]);
    };

    /** Fetches the decks granted since the last call and hands them over (or queues them). */
    async function pull() {
      for (const doc of await tauri.core.invoke("take_opened")) {
        try {
          const deck = { name: doc.name, bytes: deckBuffer(await tauri.core.invoke("read_opened", { id: doc.id })) };
          if (ready) send(deck);
          else queue.push(deck);
        } catch (error) {
          onError(`${doc.name}: ${message(error)}`);
          report("error", `${doc.name}: ${message(error)}`);
        }
      }
    }

    /** The window's message listener: only the player frame's own messages count. */
    function onMessage(event) {
      if (event.source !== frame) return;
      const data = event.data || {};
      if (data.type === "keynote:ready" && !ready) {
        ready = true;
        queue.splice(0).forEach(send);
        markReady();
      } else if (data.type === "keynote:opened") {
        report("opened", `slides=${data.slides}`);
      } else if (data.type === "keynote:failed") {
        report("error", "the player could not open the deck");
      }
    }

    /** Listens for later opens, pulls the decks given at launch, and reports `ready` once
     * the player listens if none was given (else the player's answer is the report). */
    async function start() {
      await tauri.event.listen(OPENED_EVENT, () => pull().catch((error) => onError(`open: ${message(error)}`)));
      await pull();
      await playerReady;
      if (handedOver === 0) await report("ready", "player listens, no deck given");
    }

    return { pull, onMessage, start, report };
  }

  /** Wires desktop.html: the listener first, then the frame's src, so keynote:ready is
   * never missed. */
  function install(win, doc) {
    const frame = doc.getElementById("player");
    const note = doc.getElementById("desktop-error");
    const tauri = tauriApi(win);
    if (tauri) {
      const origin = win.location.origin && win.location.origin !== "null" ? win.location.origin : "*";
      const onError = (text) => {
        note.textContent = text;
        note.hidden = false;
      };
      const host = createHost(tauri, frame.contentWindow, origin, onError);
      win.addEventListener("message", host.onMessage);
      host.start().catch((error) => {
        onError(message(error));
        host.report("error", message(error));
      });
    }
    frame.src = PLAYER;
  }

  if (typeof window !== "undefined" && typeof document !== "undefined") install(window, document);
  return { OPENED_EVENT, createHost, deckBuffer, tauriApi, install };
});
