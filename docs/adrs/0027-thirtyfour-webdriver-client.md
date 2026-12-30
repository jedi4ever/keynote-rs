# 0027. thirtyfour replaces fantoccini for the browser tests

Status: accepted (2026-12-30). Supersedes the choice of WebDriver client in
[ADR 0019](0019-browser-end-to-end-tests.md); the rest of 0019 stands.

## Context

ADR 0019 drove headless Chrome through `fantoccini`. `make deny` then only passed because
`deny.toml` ignored RUSTSEC-2026-0594: `cookie` 0.16.2 (nonce reuse in private jars after
`fork()`, fixed in 0.18.3). `cookie` 0.16 came in only through `webdriver` 0.54, which pins
it and is a dependency of `fantoccini` 0.22; both were the latest releases, so no update could
remove it. The owner wants the advisory fixed rather than ignored, while keeping a standard
Rust WebDriver crate.

## Decision

- **`thirtyfour` 0.38**, the other established Rust WebDriver client (MIT/Apache-2.0,
  maintained), as `thirtyfour = { version = "0.38", default-features = false,
  features = ["reqwest"] }`. Its protocol types are its own, so neither `webdriver` nor
  `cookie` enters the tree (`cargo tree -i cookie` and `cargo tree -i webdriver` find
  nothing).
- **Still no TLS stack.** The `reqwest` feature alone uses plain HTTP to chromedriver on
  `127.0.0.1`; the default `rustls` feature, `native-tls`, `bidi` and `cdp-events` (which
  pull rustls) and `manager` (driver downloads) stay off. No rustls, OpenSSL, native-tls,
  aws-lc-rs or ring crate is in `Cargo.lock`.
- **Same tests, same rules.** The eight tests, the skip rule (a note on standard error
  without Chrome or chromedriver; `KN_E2E_REQUIRED=1` from `make e2e` makes it a failure),
  the static mutex, the killed-on-drop child processes and the run-time repository paths are
  unchanged. Only the harness and page helpers changed: `DesiredCapabilities::chrome()` with
  the Chrome binary and headless arguments, `execute` (its result's JSON), `action_chain`
  key presses, `set_window_rect`, `find(By::Css / By::LinkText)`. The session ends through
  `WebDriver::run_and_quit`, which quits Chrome also when a check panics and re-raises the
  panic, instead of the spawned task used with `fantoccini`.
- **Dependencies.** `fantoccini` and `hyper-util` are gone; `tokio` (`rt`, `time`) and
  `serde_json` stay as dev-dependencies. The RUSTSEC-2026-0594 ignore is removed from
  `deny.toml` and `make deny` passes without any advisory ignore.

## Consequences

- The advisory is fixed, not waived; a future advisory in the test client shows up in
  `make deny` again instead of being hidden by an old ignore.
- `thirtyfour` warns (and blocks the executor briefly) if a session is dropped without
  quitting; `run_and_quit` avoids that path in every test.
- The dependency tree for the browser tests is smaller: no `webdriver`, `cookie`,
  `hyper-util` direct dependency or `time` crate from the old client.
