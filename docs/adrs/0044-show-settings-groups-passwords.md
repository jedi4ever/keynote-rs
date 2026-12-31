# 0044. Show settings, slide groups, password-protected decks

Status: accepted (2026-12-31).

## Context

A survey of other Keynote projects (rows 9 and 14 of the capability survey) listed what
they cover and we did not: the show settings (presentation type, loop, restart when idle,
play on open, the self-playing delays), slide groups (the outline nesting of the slide
navigator) and opening password-protected decks. `kn info` also left out document facts
the files store next to these: the slide size, the format version, the builds of Keynote
that saved the file, the language. A locked deck was refused only when it had a password
hint (`.iwph`), with a message that did not say how to open it.

Every public deck (the corpus, Tika's and cupertino-files' public decks) stores Keynote's
default show settings, and none is password protected. Public password-protected Pages
and Numbers files with stated passwords exist: Apache Tika's `testPagesPwdProtected.pages`
(iWork '09, password in its test) and numbers-parser's `encrypted.numbers` and
`encrypted-non-latin.numbers` (iWork '13+, passwords in its tests).

## Decision

- **Show settings** (`Presentation::show`, `ShowSettings`): type, loop, slide and build
  delays, restart when idle, idle time, play on open. Only values a deck shows are decoded:
  Keynote 2-5 `play-mode="interactive"` (Normal), `mode="once"` (no loop),
  `kiosk-slide-delay` / `kiosk-build-delay`, `idle-timer-active`; Keynote 6+ show fields 10
  and 11 (delays) and 16 (idle time), matched by their values against Keynote 2-5's. Any
  other stored value is kept in `ShowSettings::unread` and printed by `kn info`; the Keynote
  6+ flags 8, 9, 15 and 18 are listed when set. Nothing is guessed.
- **Present mode honours them** from a `data-show` JSON on the deck element: a looping show
  starts again after the last slide, a self-playing one moves on after the stored delays,
  a links-only one ignores clicks and keys, `restart` goes back to the first slide after
  the idle time, `autoplay` presents on open. Readers produce only the defaults today, so
  the browser tests set the other types on the page; the code is in place for the first
  deck that stores them (coverage deck 85, 87, 88). Per-slide automatic advance was
  already read (Keynote 2-5 transitions) and played.
- **Slide groups** (`Slide::depth`): Keynote 2-5 `key:slide key:depth`, Keynote 6 node
  nesting, newer files slide node field 21 minus 1. Frames carry `data-depth`; the grid
  sets indented tiles in and marks their number, the info pane names the level and the
  group's slide. Collapsed groups: no sample (coverage deck 86).
- **Document facts** (`Presentation::facts`, `DocumentFacts`): Keynote 2-5 `key:version`,
  the build history (`buildVersionHistory.plist`), Keynote 1's application and time stamp,
  Keynote 6+'s language (document field 3.3) and locale (3.1.4). Shown in `kn info` (with
  the slide size) and the info pane. No deck stores creation or modification dates.
- **Passwords** (`iwork_core::package::Package::unlock`, `keynote::open_with_password`,
  `kn --password` / `KN_PASSWORD`): both lock layouts are read (iWork '09: records in the
  zip directory, fixed salt, methods `0x636b` / `0x636c`; iWork '13+: `.iwpv2`), the key is
  PBKDF2-HMAC-SHA1 into AES-128-CBC and checked against the stored check block before
  anything is decrypted. Implemented because the public Pages and Numbers samples prove it
  end to end: every entry decrypts, the Pages XML inflates to its stored size, the Numbers
  components decode to 626 objects with none damaged, and a wrong password is refused.
  Keynote decks use the same iWork container and password command, but no public Keynote
  sample is locked: that part is inferred (coverage deck 89). A locked package with a
  nested `Index.zip` (Keynote 6.0-6.2) is refused as not supported. The PBKDF2 iteration
  count comes from the file and is capped at 10,000,000. The web player has no password
  prompt yet.
- A locked deck is found by `.iwpv2` (or the iWork '09 records) as well as `.iwph`; the
  error carries the hint, and `kn` adds how to give the password.
- **Dependencies:** RustCrypto `aes`, `cbc`, `pbkdf2` (with `hmac`), `sha1`, `sha2` (MIT or
  Apache-2.0, pure Rust, `cargo deny` clean): standard crates for standard algorithms.

## Consequences

Show settings, groups and facts are visible in `kn info` and the viewer; present mode is
ready for show types no public deck has. Password-protected decks open with their
password, proven on the container shared with Pages and Numbers. The coverage deck's
section R (85-90) decides the values still unknown: the other presentation types, loop,
play on open and restart flags in both generations, collapsed groups, which locale field
Keynote's Language & Region writes, and a locked Keynote deck. The sources read are listed
in `docs/prior-art.md`; libetonyek prints none of these facts, so there is no differential
comparison for them.
