# 0029. The web player rasterises PDF pictures too

Status: accepted (2026-12-31). Supersedes the wasm gate of [0028](0028-pdf-pictures-rasterised.md).

## Context

ADR 0028 kept the PDF rasteriser (`hayro`) out of the web player's WebAssembly module: it
makes the module about four times bigger (about 1.1 MB to 4.4 MB before `wasm-opt`, 0.5 MB
to 1.9 MB gzipped), and the smoke test's `file://` run no longer finished inside its
20 second budget. PDF pictures therefore stayed missing in the player.

## Decision

The owner's call: a player that shows every picture matters more than its download size,
and a few megabytes is still small. `hayro` is a dependency for every target; the
`cfg(target_arch)` gates are gone. The smoke test's virtual-time budget stays, and its host page holds a request open until the player answers, because virtual time does not wait for the module to compile
(the `file://` page loads the module from a script file, which takes longer to decode).

## Consequences

- One behaviour everywhere: `kn serve`, `kn html`, exported zips and the web player all
  show PDF pictures as PNG.
- The player's first load is larger; the module is cached after that.
- The limits of ADR 0028 (first page only, pixel caps, no time limit) apply in the browser
  as well: a slow PDF blocks the page while it renders.
