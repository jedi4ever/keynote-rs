/* The static Keynote player (ADR 0017, docs/web-player.md): pick or drop a zipped .key
   file, or let ?src= / postMessage bring one; the deck is parsed by the wasm module in
   this tab and shown in a fresh <iframe srcdoc> driven by kn serve's viewer.js. Nothing
   is uploaded: media become blob: URLs. A desktop shell would be `window.__TAURI__`; the
   page does not need to know. */
(function (root) {
  "use strict";
  const doc = document;
  const $ = (id) => doc.getElementById(id);
  const params = root.KeynoteParams.playerParams(location.search);
  const engine = root.KeynoteEngine;
  let opened = null;
  let markdownUrl = null;
  let firstSlide = params.slide; // ?slide= applies to the first deck only

  const status = (text) => {
    $("status").hidden = !text;
    $("status").textContent = text || "";
  };
  /** Adds a line to the error note; null clears it. */
  const showError = (text) => {
    const note = $("error");
    note.textContent = text ? `${note.textContent ? `${note.textContent}\n` : ""}${text}` : "";
    note.hidden = !note.textContent;
  };

  const link = (id, href, name) => {
    const a = $(id);
    a.hidden = !href;
    if (href) a.setAttribute("href", href);
    if (name) a.setAttribute("download", name);
  };

  /** Shows the page in a new frame (a fresh viewer.js each time); resolves the frame count. */
  function show(page) {
    const frame = doc.createElement("iframe");
    frame.id = "deck";
    frame.title = "slides";
    frame.setAttribute("allow", "fullscreen");
    frame.setAttribute("allowfullscreen", "");
    const loaded = new Promise((resolve) => frame.addEventListener("load", resolve, { once: true }));
    frame.srcdoc = page;
    $("stage").replaceChildren(frame);
    $("stage").hidden = false;
    $("landing").hidden = true;
    return loaded.then(() => {
      const inner = frame.contentWindow;
      if (firstSlide) {
        const slide = inner.document.getElementById(`s${firstSlide}`);
        inner.location.hash = `#${firstSlide}`;
        // viewer.js resizes the frames once its ResizeObserver fires, which moves the
        // scroll position: centre the slide again after that.
        if (slide) setTimeout(() => slide.scrollIntoView({ block: "center" }), 200);
      }
      firstSlide = null;
      inner.focus();
      return frame.contentDocument.querySelectorAll(".deck .frame").length;
    });
  }

  /** Opens a deck's bytes; resolves the number of slide frames shown, or null on failure. */
  async function openBytes(name, bytes) {
    showError(null);
    status(`opening ${name}…`);
    try {
      const next = await engine.openDeck(name, bytes);
      engine.release(opened);
      opened = next;
      if (markdownUrl) URL.revokeObjectURL(markdownUrl);
      markdownUrl = URL.createObjectURL(new Blob([next.markdown], { type: "text/markdown;charset=utf-8" }));
      link("markdown", markdownUrl, `${next.title}.md`);
      $("title").textContent = `${next.title} · ${next.info.slides} slides`;
      doc.title = `${next.title} · Keynote player`;
      $("open-another").hidden = false;
      const frames = await show(next.page);
      status(null);
      return frames;
    } catch (error) {
      status(null);
      showError(`${name}: ${error && error.message ? error.message : error}`);
      return null;
    }
  }

  async function openFile(file) {
    if (root.KeynoteParams.overCap(file.size)) {
      showError(`${file.name} is ${file.size} bytes, over the player's limit of ${root.KeynoteParams.MAX_FILE_BYTES} bytes`);
      return;
    }
    status(`reading ${file.name}…`);
    await openBytes(file.name, new Uint8Array(await file.arrayBuffer()));
  }

  const BUNDLE_HELP = "is a folder (a Keynote package). Zip it first: in Finder, right-click it, "
    + "choose Compress, and drop or pick the .zip. Zipped .key files open as they are.";

  function dropped(event) {
    event.preventDefault();
    doc.body.classList.remove("dragging");
    const item = event.dataTransfer.items && event.dataTransfer.items[0];
    const entry = item && item.webkitGetAsEntry ? item.webkitGetAsEntry() : null;
    if (entry && entry.isDirectory) {
      showError(`${entry.name} ${BUNDLE_HELP}`);
      return;
    }
    const file = event.dataTransfer.files[0];
    if (file) openFile(file);
  }

  function install() {
    if (params.embed) doc.body.classList.add("embed");
    if (params.problems.length) showError(`ignored in the address: ${params.problems.join("; ")}`);
    const pick = $("pick");
    pick.addEventListener("change", () => {
      if (pick.files[0]) openFile(pick.files[0]);
      pick.value = "";
    });
    $("choose").addEventListener("click", () => pick.click());
    $("open-another").addEventListener("click", () => pick.click());
    doc.addEventListener("dragover", (event) => {
      event.preventDefault();
      doc.body.classList.add("dragging");
    });
    doc.addEventListener("dragleave", (event) => {
      if (!event.relatedTarget) doc.body.classList.remove("dragging");
    });
    doc.addEventListener("drop", dropped);
    /* Keys pressed while the player's own bar has the focus go to the slides. */
    doc.addEventListener("keydown", (event) => {
      const frame = $("deck");
      if (!frame || event.target.closest("input, button, a") || event.metaKey || event.ctrlKey || event.altKey) return;
      frame.contentWindow.focus();
      frame.contentDocument.body.dispatchEvent(new KeyboardEvent("keydown", { key: event.key, bubbles: true, cancelable: true }));
      event.preventDefault();
    });
    if (params.src) {
      $("landing").hidden = true;
      status("connecting…");
    }
    root.KeynoteEmbedding.install(params, {
      openBytes, showError, status,
      links: ({ full, download, name }) => {
        link("full", full);
        link("download", download, name);
      },
    }, root);
    engine.api().catch((error) => showError(`the WebAssembly module did not load: ${error.message}`));
  }

  install();
})(this);
