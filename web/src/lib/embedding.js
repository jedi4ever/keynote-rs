/* Embedding, the player's side (ADR 0017, docs/embedding.md): ?src= opens a remote deck,
   and inside an iframe the page listens for decks the host page posts. Out to the host go
   only keynote:ready and, for a deck the host sent or the URL named, {slides} or a bare
   keynote:failed. A deck the reader drops into an embedded player sends nothing. */
(function (root) {
  "use strict";
  const { fetchRemote } = root.KeynoteRemote;
  const { failedMessage, openedMessage, openRequest, readyMessage } = root.KeynoteMessages;

  /** The player URL for a remote deck (relative to this page, so any copy works). */
  function fullPlayerUrl(base, src, slide) {
    const url = new URL("./", base);
    url.search = "";
    url.searchParams.set("src", src);
    if (slide) url.searchParams.set("slide", String(slide));
    return url.href;
  }

  /**
   * Wires the URL parameters and the message listener. `player`: {openBytes(name, bytes)
   * resolving the slide count or null, showError(text), status(text|null), links({full,
   * download, name})}.
   */
  function install(params, player, win) {
    const framed = Boolean(win.parent) && win.parent !== win;
    let blobUrl = null;
    const notify = (slides, target, origin) => {
      if (target) target.postMessage(slides === null ? failedMessage() : openedMessage(slides), origin);
    };

    if (params.src) {
      const src = params.src;
      fetchRemote(src, { onProgress: player.status })
        .then(async (file) => {
          player.status(null);
          if (params.embed) player.links({ full: fullPlayerUrl(win.document.baseURI, src, params.slide), download: src, name: file.name });
          const slides = await player.openBytes(file.name, file.bytes);
          notify(slides, framed ? win.parent : null, "*");
        }, (error) => {
          player.status(null);
          player.showError(error.message);
          notify(null, framed ? win.parent : null, "*");
        });
    }

    if (!framed) return;
    win.addEventListener("message", async (event) => {
      if (event.source !== win.parent) return;
      const request = openRequest(event.data);
      if (!request) return;
      const bytes = new Uint8Array(request.bytes);
      if (blobUrl) URL.revokeObjectURL(blobUrl);
      blobUrl = URL.createObjectURL(new Blob([bytes], { type: "application/octet-stream" }));
      if (params.embed) player.links({ full: null, download: blobUrl, name: request.name });
      const slides = await player.openBytes(request.name, bytes);
      // A file:// or sandboxed host has the opaque origin "null": only "*" reaches it.
      notify(slides, event.source, event.origin && event.origin !== "null" ? event.origin : "*");
    });
    win.parent.postMessage(readyMessage(), "*");
  }

  root.KeynoteEmbedding = { install, fullPlayerUrl };
})(this);
