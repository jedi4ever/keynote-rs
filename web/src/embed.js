/* The drop-in embed script (docs/embedding.md, ADR 0017). On a host page:
     <script src="https://OWNER.github.io/keynote-rs/embed.js" defer></script>
     <keynote-player src="https://raw.githubusercontent.com/.../talk.key" slide="3" height="540"></keynote-player>
   The element makes a sandboxed iframe of the player in its embed mode (?embed=1&src=...).
   Without CORS on the deck's host, hand it the bytes instead: element.open(name, arrayBuffer).
   The player is the one beside this script unless the `player` attribute names another.
   A self-contained classic script (no imports), so it can be copied to any host as it is;
   in Node it is a CommonJS module for the tests. */
(function (root, factory) {
  const script = typeof document !== "undefined" ? document.currentScript : null;
  const api = factory(script && script.src);
  if (typeof module === "object" && module.exports) module.exports = api;
  else root.KeynotePlayerEmbed = api;
  if (typeof customElements !== "undefined" && typeof HTMLElement !== "undefined") api.define(customElements, HTMLElement);
})(this, function (scriptSrc) {
  "use strict";
  /** The published player, only when the script's own address is unknown. */
  const PLAYER_URL = "https://jedi4ever.github.io/keynote-rs/";
  /**
   * The iframe's sandbox: allow-scripts (the player is JavaScript and WebAssembly);
   * allow-same-origin (the player keeps its own origin, so it can load its wasm module and
   * its deck frame; it gets no access to the host, another origin); allow-downloads (the
   * Markdown and .key links); allow-popups and allow-popups-to-escape-sandbox ("open in
   * full player" opens a normal tab). Not given: forms, modals, top navigation.
   */
  const SANDBOX = "allow-scripts allow-same-origin allow-downloads allow-popups allow-popups-to-escape-sandbox";
  const DEFAULT_HEIGHT = 540;

  /** The https URL `raw` names (relative URLs resolve against `base`), or null. */
  function httpsUrl(raw, base) {
    try {
      const url = new URL(String(raw || "").trim(), base);
      return url.protocol === "https:" && !url.username && !url.password ? url.href : null;
    } catch (e) {
      return null;
    }
  }

  /** The player URL for a deck: `base` + ?embed=1&src=..&slide=.. (bad values dropped). */
  function playerUrl(base, options) {
    const { src, slide, embed = true } = options || {};
    const url = new URL(base);
    url.search = "";
    url.hash = "";
    if (embed) url.searchParams.set("embed", "1");
    const deck = src ? httpsUrl(src) : null;
    if (deck) url.searchParams.set("src", deck);
    if (/^[1-9][0-9]{0,5}$/.test(String(slide || ""))) url.searchParams.set("slide", String(slide));
    return url.href;
  }

  /** A CSS height from the `height` attribute: pixels 100..10000, else 540. */
  function frameHeight(raw) {
    const value = Number(raw);
    return Number.isInteger(value) && value >= 100 && value <= 10000 ? value : DEFAULT_HEIGHT;
  }

  /** The player folder: beside this script, else the published player. */
  function defaultPlayer() {
    try {
      return new URL("./", scriptSrc).href;
    } catch (e) {
      return PLAYER_URL;
    }
  }

  function define(registry, Base) {
    class KeynotePlayer extends Base {
      static get observedAttributes() { return ["src", "slide", "height", "player", "title"]; }

      connectedCallback() { this.render(); }

      attributeChangedCallback() { if (this.isConnected) this.render(); }

      render() {
        const shadow = this.shadowRoot || this.attachShadow({ mode: "open" });
        const base = new URL(this.getAttribute("player") || defaultPlayer(), document.baseURI).href;
        const src = this.getAttribute("src");
        const deck = src ? httpsUrl(src, document.baseURI) : null;
        const frame = document.createElement("iframe");
        frame.src = playerUrl(base, { src: deck, slide: this.getAttribute("slide") });
        frame.setAttribute("sandbox", SANDBOX);
        frame.setAttribute("allow", "fullscreen");
        frame.setAttribute("allowfullscreen", "");
        frame.setAttribute("referrerpolicy", "no-referrer");
        frame.title = this.getAttribute("title") || "Keynote deck";
        frame.style.cssText = `display:block;width:100%;height:${frameHeight(this.getAttribute("height"))}px;border:1px solid #ccc;box-sizing:border-box`;
        const note = document.createElement("p");
        note.textContent = src && !deck ? `keynote-player: src must be an https URL (${src})` : "";
        note.hidden = !note.textContent;
        shadow.replaceChildren(note, frame);
        this.frame = frame;
        const origin = new URL(base).origin;
        this.origin = origin === "null" ? "*" : origin;
        this.ready = new Promise((resolve) => { this.markReady = resolve; });
        if (!this.listening) {
          this.listening = true;
          window.addEventListener("message", (event) => this.receive(event));
        }
      }

      receive(event) {
        if (!this.frame || event.source !== this.frame.contentWindow) return;
        if (this.origin !== "*" && event.origin !== this.origin) return;
        const data = event.data;
        if (data && typeof data.type === "string" && data.type.startsWith("keynote:")) {
          if (data.type === "keynote:ready") this.markReady();
          this.dispatchEvent(new CustomEvent(data.type.replace(":", "-"), { detail: data }));
        }
      }

      /** Opens `bytes` (an ArrayBuffer, transferred) named `name` in the frame. */
      async open(name, bytes) {
        await this.ready;
        this.frame.contentWindow.postMessage({ type: "keynote:open", name: String(name), bytes }, this.origin, [bytes]);
      }
    }
    if (!registry.get("keynote-player")) registry.define("keynote-player", KeynotePlayer);
  }

  return { PLAYER_URL, SANDBOX, httpsUrl, playerUrl, frameHeight, define };
});
