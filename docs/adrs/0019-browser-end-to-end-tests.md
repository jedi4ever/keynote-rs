# 0019. Browser end-to-end tests with WebDriver

Status: accepted (2026-12-30)

## Context

The `kn serve` viewer is mostly behaviour in `viewer.js`: keyboard navigation, the JS slide
fit, the scroll-tracked info and notes panes, shrink-to-fit text, the thumbnail and diff
overlays. Rust tests of the served HTML cannot see any of it, and the web player (ADR 0017)
reuses the same script, so a regression breaks two products. `make web-smoke` only checks
that the player shows a deck's slides, through a Python script. The owner asked for "the
standard approach for e2e testing for Rust projects".

## Decision

- **WebDriver through `fantoccini`.** WebDriver is the W3C standard every browser vendor
  ships a driver for; `fantoccini` is the established async Rust client (MIT/Apache-2.0,
  maintained). The tests are ordinary `cargo test` integration tests
  (`crates/keynote-cli/tests/viewer_e2e.rs` and the files in `tests/viewer_e2e/`), so they
  use the same assertions, runner and gates as every other test. Chrome DevTools Protocol
  crates were not chosen: they tie the tests to one browser and a moving protocol.
- **No TLS stack.** The tests only talk to a local chromedriver over `http://127.0.0.1`, so
  `fantoccini` is used with `default-features = false` and `hyper-util`'s plain
  `HttpConnector` (`ClientBuilder::new`): neither OpenSSL nor rustls (and its C crypto
  backend) is built. Dev-dependencies only: `fantoccini`, `hyper-util`, `tokio` (`rt`,
  `time`), `serde_json`; all pass `make deny`.
- **Against the real binary.** Each test builds small decks with `iwork-testkit` (Keynote
  2-5 XML in a zip, a 1 x 1 GIF as Keynote's thumbnail; never third-party files) into a
  temporary folder, starts `kn serve --addr 127.0.0.1:0` (port 0 is supported and the bound
  address is printed) and a chromedriver on a free port, and drives headless Chrome. Child
  processes are killed on drop, the Chrome session is closed also when a check fails, and a
  static mutex runs the browser tests one at a time. Repository paths are read at run time.
- **chromedriver from Chrome for Testing.** `tools/e2e/chromedriver.sh` reads the installed
  Chrome's version, picks that build's chromedriver (else the newest of the same major) from
  the Chrome for Testing `known-good-versions-with-downloads.json`, checks the download
  against the MD5 Google's storage reports (`x-goog-hash`), checks the driver's major version
  against Chrome's, and caches it in `~/.cache/kn-e2e/` (idempotent; offline once cached).
- **Skipping rule.** Without Chrome or chromedriver (`KN_CHROME`, `KN_CHROMEDRIVER`, the
  cached driver, or `PATH`), or when no session starts, a test prints
  `skipping browser test NAME: ...` on standard error and passes, so `make check` works on
  machines without Chrome. `make e2e` sets `KN_E2E_REQUIRED=1`, which turns every skip into
  a failure; it fetches the driver first.

## Consequences

- `make check` runs the browser tests wherever Chrome and a driver are present (about 15 s)
  and skips them elsewhere; a skip is visible but not a failure, so CI without Chrome stays
  green and does not prove the viewer. `make e2e` is the command that proves it.
- The first browser test already found a viewer bug: toggling a pane re-centred the slide
  before the slides were re-fitted, leaving the current slide partly scrolled out.
- A Chrome major release needs a new driver; the script picks it up on the next run.
