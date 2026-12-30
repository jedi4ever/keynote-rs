/* The postMessage protocol between a host page and the player in its iframe (ADR 0017,
   docs/embedding.md). Data flows in: the host sends a deck's bytes. Out go only the
   readiness note and, for a deck the host sent or the URL named, its slide count: never
   text, names or bytes of a deck. Shapes are checked exactly; anything else is ignored. */
(function (root, factory) {
  const params = typeof require === "function" ? require("./params.js") : root.KeynoteParams;
  const api = factory(params);
  if (typeof module === "object" && module.exports) module.exports = api;
  else root.KeynoteMessages = api;
})(this, function (params) {
  "use strict";
  const PROTOCOL = 1;
  const OPEN_KEYS = ["bytes", "name", "type"];
  const MAX_NAME = 255;

  /** {type: "keynote:ready", protocol}: the player listens now. */
  function readyMessage() {
    return { type: "keynote:ready", protocol: PROTOCOL };
  }

  /** {type: "keynote:opened", slides}: the slide frames the page shows. */
  function openedMessage(slides) {
    return { type: "keynote:opened", slides: Number.isInteger(slides) && slides >= 0 ? slides : null };
  }

  /** {type: "keynote:failed"}: the deck did not open (no reason: it could quote the file). */
  function failedMessage() {
    return { type: "keynote:failed" };
  }

  function plainObject(value) {
    if (value === null || typeof value !== "object" || Array.isArray(value)) return false;
    const proto = Object.getPrototypeOf(value);
    return proto === Object.prototype || proto === null;
  }

  /**
   * The deck in a `keynote:open` message as {name, bytes}, or null for anything else:
   * exactly the keys type, name, bytes; name 1 to 255 characters without control
   * characters or slashes; bytes an ArrayBuffer of 1 byte up to the file cap.
   */
  function openRequest(data, cap) {
    if (!plainObject(data) || data.type !== "keynote:open") return null;
    const keys = Object.keys(data).sort();
    if (keys.length !== OPEN_KEYS.length || keys.some((key, i) => key !== OPEN_KEYS[i])) return null;
    const { name, bytes } = data;
    if (typeof name !== "string" || name.length === 0 || name.length > MAX_NAME || /[\u0000-\u001f\u007f/\\]/.test(name)) return null;
    // ArrayBuffer from another window fails instanceof; the tag still says what it is.
    const isBuffer = bytes instanceof ArrayBuffer || Object.prototype.toString.call(bytes) === "[object ArrayBuffer]";
    if (!isBuffer || bytes.byteLength === 0 || bytes.byteLength > (cap || params.MAX_FILE_BYTES)) return null;
    return { name, bytes };
  }

  return { PROTOCOL, readyMessage, openedMessage, failedMessage, openRequest };
});
