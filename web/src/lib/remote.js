/* Fetching the deck ?src= names (ADR 0017): one GET started by the URL the reader opened,
   no cookies or credentials, no referrer, CORS mode; at most the player's file cap is read
   (Content-Length first, then the bytes as they arrive). Failures say what the host must do. */
(function (root, factory) {
  const params = typeof require === "function" ? require("./params.js") : root.KeynoteParams;
  const api = factory(params);
  if (typeof module === "object" && module.exports) module.exports = api;
  else root.KeynoteRemote = api;
})(this, function (params) {
  "use strict";

  /** What a fetch() TypeError almost always means here: no CORS header on the file. */
  function networkHelp(url) {
    let host = url;
    try {
      host = new URL(url).host;
    } catch (e) {
      host = url;
    }
    return `could not fetch ${url}: the network failed or ${host} does not let other sites read the file. `
      + "The host must send Access-Control-Allow-Origin (* or this site's origin); "
      + "raw.githubusercontent.com does (link to the raw file, not the github.com page). "
      + "Or download the deck and drop it here.";
  }

  const tooBig = (bytes, cap) => new Error(`the file is ${bytes} bytes or more, over the limit of ${cap} bytes; not fetched`);

  async function readCapped(response, cap, onProgress) {
    if (!response.body || typeof response.body.getReader !== "function") {
      const buffer = await response.arrayBuffer();
      if (params.overCap(buffer.byteLength, cap)) throw tooBig(buffer.byteLength, cap);
      return new Uint8Array(buffer);
    }
    const reader = response.body.getReader();
    const parts = [];
    let total = 0;
    for (;;) {
      const { done, value } = await reader.read();
      if (done) break;
      total += value.byteLength;
      if (params.overCap(total, cap)) {
        await reader.cancel();
        throw tooBig(total, cap);
      }
      parts.push(value);
      onProgress(`downloading ${(total / 1048576).toFixed(1)} MB`);
    }
    const bytes = new Uint8Array(total);
    let offset = 0;
    for (const part of parts) {
      bytes.set(part, offset);
      offset += part.byteLength;
    }
    return bytes;
  }

  /**
   * Fetches `url` (already checked by checkSource): resolves {name, bytes}.
   * `options`: {fetch, cap, onProgress, signal}.
   */
  async function fetchRemote(url, options) {
    const opts = options || {};
    const doFetch = opts.fetch || globalThis.fetch.bind(globalThis);
    const cap = opts.cap || params.MAX_FILE_BYTES;
    const onProgress = opts.onProgress || (() => {});
    onProgress("connecting");
    let response;
    try {
      response = await doFetch(url, {
        method: "GET", mode: "cors", credentials: "omit", referrerPolicy: "no-referrer",
        redirect: "follow", cache: "no-store", signal: opts.signal,
      });
    } catch (error) {
      if (error && error.name === "AbortError") throw new Error("cancelled");
      throw new Error(networkHelp(url));
    }
    if (!response.ok) {
      throw new Error(`could not fetch ${url}: HTTP ${response.status}${response.statusText ? ` ${response.statusText}` : ""}`);
    }
    const declared = Number(response.headers.get("content-length"));
    if (params.overCap(declared, cap)) throw tooBig(declared, cap);
    const bytes = await readCapped(response, cap, onProgress);
    return { name: params.nameFromUrl(url), bytes };
  }

  return { fetchRemote, networkHelp };
});
