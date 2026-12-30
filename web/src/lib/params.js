/* What the player's URL may ask for (docs/embedding.md, ADR 0017): ?src= a remote deck to
   open (https only), slide= the first slide shown, embed=1 the minimal chrome. Everything
   else in the query is ignored; a bad value is dropped with a note, never used.
   A classic script (no modules: the player also runs from file:// and in a desktop shell);
   in Node it is a CommonJS module for the tests. */
(function (root, factory) {
  const api = factory();
  if (typeof module === "object" && module.exports) module.exports = api;
  else root.KeynoteParams = api;
})(this, function () {
  "use strict";
  /** The player's file cap: keynote_wasm::MAX_FILE_BYTES (512 MiB). */
  const MAX_FILE_BYTES = 512 * 1024 * 1024;
  const MAX_SRC = 2048;
  const MAX_SLIDE = 100000;

  /** The https URL `raw` names, normalised, as {url}, or {error}. */
  function checkSource(raw) {
    if (typeof raw !== "string" || raw.length === 0) return { error: "src is empty" };
    if (raw.length > MAX_SRC) return { error: `src is longer than ${MAX_SRC} characters` };
    if (/[\u0000-\u0020\u007f-\u009f]/.test(raw)) return { error: "src contains spaces or control characters" };
    let url;
    try {
      url = new URL(raw);
    } catch (e) {
      return { error: "src is not an absolute URL" };
    }
    if (url.protocol !== "https:") return { error: `src must be an https:// URL (not ${url.protocol})` };
    if (url.username || url.password) return { error: "src may not carry a user name or password" };
    if (!url.hostname) return { error: "src has no host" };
    return { url: url.href };
  }

  /** A slide number 1..100000 from `raw`, or null. */
  function checkSlide(raw) {
    if (!/^[0-9]{1,6}$/.test(String(raw || ""))) return null;
    const slide = Number(raw);
    return slide >= 1 && slide <= MAX_SLIDE ? slide : null;
  }

  /** Whether a byte count (Content-Length or bytes read so far) is over the cap. */
  function overCap(bytes, cap) {
    return Number.isFinite(bytes) && bytes > (cap || MAX_FILE_BYTES);
  }

  /** The parameters in `search` (location.search): {src, slide, embed, problems}. */
  function playerParams(search) {
    const query = new URLSearchParams(search || "");
    const out = { src: null, slide: null, embed: false, problems: [] };
    if (query.has("src")) {
      const checked = checkSource(query.get("src"));
      if (checked.url) out.src = checked.url;
      else out.problems.push(checked.error);
    }
    if (query.has("slide")) {
      out.slide = checkSlide(query.get("slide"));
      if (!out.slide) out.problems.push("slide must be a whole number from 1");
    }
    out.embed = ["1", "true", "yes"].includes(String(query.get("embed") || "").toLowerCase());
    return out;
  }

  /** The file name a URL's last path segment gives (decoded, cleaned), or deck.key. */
  function nameFromUrl(href) {
    let segment = "";
    try {
      segment = decodeURIComponent(new URL(href).pathname.split("/").pop() || "");
    } catch (e) {
      segment = "";
    }
    const clean = segment.replace(/[\u0000-\u001f\u007f/\\]/g, "").trim().slice(0, 200);
    return clean || "deck.key";
  }

  return { MAX_FILE_BYTES, checkSource, checkSlide, overCap, playerParams, nameFromUrl };
});
