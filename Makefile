# One entry point for every gate. `make check` is what the hooks run.
PYTHON ?= /usr/bin/python3
export CARGO_INCREMENTAL = 0
export CARGO_PROFILE_DEV_DEBUG = 0
export CARGO_PROFILE_TEST_DEBUG = 0

.PHONY: check fmt lint lint-md lint-python lint-shell doc test test-python file-size deny corpus differential macos cli-docs lint-web test-web web web-smoke fonts

check: fmt lint lint-md lint-python lint-shell file-size doc test test-python lint-web test-web readme-matrix-check desktop-static

fmt:
	cargo fmt --all -- --check

lint:
	cargo clippy --workspace --all-targets -- -D warnings

lint-python:
	uvx --quiet ruff check scripts tools
	uvx --quiet ruff format --check scripts tools

lint-shell:
	shellcheck .githooks/pre-commit .githooks/pre-push tools/corpus/*.sh
	shellcheck -s sh install.sh scripts/package.sh scripts/build-macos.sh
	shellcheck scripts/build-web.sh
	shellcheck tools/e2e/chromedriver.sh
	shellcheck tools/fonts/fetch_mac_fonts.sh
	shellcheck tools/pptx/*.sh

lint-md:
	uvx --quiet --from pymarkdownlnt pymarkdown -d md013,md024,md033 scan README.md AGENTS.md docs

# Rustdoc with warnings as errors; library crates have `missing_docs`.
doc:
	RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --workspace --quiet

test:
	cargo test --workspace --quiet

# Regenerate docs/cli.md from the help text (a test fails when it drifts).
cli-docs:
	KN_BLESS_CLI_DOCS=1 cargo test --quiet -p keynote-cli --test cli_doc_test

test-python:
	cd scripts && $(PYTHON) -m unittest -q test_check_file_size

file-size:
	$(PYTHON) scripts/check_file_size.py

# Permissive licences only (ADR 0004), known sources, no yanked crates.
deny:
	cargo deny check

# Fetch the public test corpus into corpus/ (not committed, ADR 0003).
corpus:
	tools/corpus/fetch_corpus.sh

# Compare our reading of every corpus file with libetonyek's committed output (ADR 0003);
# fails below reports/*-baseline.txt.
differential:
	cargo run -q -p differential

# Apple's fonts for the measuring machine, from a macOS installer (docs/measuring-fonts.md).
# Never part of `check`: run it yourself, for your own use; the fonts are Apple's, are not
# redistributable and stay out of this repository. FONTS_DIR is where they go.
FONTS_DIR ?= fonts-private
fonts:
	tools/fonts/fetch_mac_fonts.sh -o $(FONTS_DIR)

# kn pptx checked outside the Rust tests (ADR 0049, docs/pptx.md): the pptx-writer examples
# and every public deck converted, each through the ECMA-376 schema check and an ONLYOFFICE
# render (Docker; AGPL, run as a separate program). Never part of `check`; install the
# checkers once with tools/pptx/setup.sh, else this prints that it skipped.
.PHONY: pptx-check
pptx-check:
	cargo build -q -p keynote-cli
	tools/pptx/check_decks.sh $(CURDIR)/target/debug/kn

# Rendered slides vs Keynote's thumbnails (headless Chrome; about 15 minutes).
thumbs:
	cargo build --release -p keynote-cli
	cd corpus/libetonyek-test/testset/Keynote && ls -d */*.key | awk '{print $$0"\t"$$0}' | \
	  python3 $(CURDIR)/tools/thumbs/compare.py --kn $(CURDIR)/target/release/kn --markdown $(CURDIR)/reports/thumbnails.md -

# One universal macOS binary (arm64 + x86_64), cross-built with Zig: dist/kn-universal2-apple-darwin.tar.gz
macos:
	sh scripts/build-macos.sh

# The static web player (ADR 0017, docs/web-player.md): its scripts parse, its unit tests
# pass (Node 18+), web/dist builds (wasm-bindgen-cli at the Cargo.lock version; wasm-opt
# when installed), and headless Chrome shows a public corpus deck's 6 slides.
lint-web:
	for f in web/src/*.js web/src/lib/*.js web/test/*.js; do node --check $$f || exit 1; done

test-web:
	node --test --test-reporter=dot web/test/*.test.js

web:
	scripts/build-web.sh

web-smoke: web
	$(PYTHON) scripts/web_smoke.py --expect 6

# Browser end-to-end tests of the kn serve viewer (ADR 0019): fetches the chromedriver for
# the installed Chrome into ~/.cache/kn-e2e/ and runs tests/viewer_e2e.rs, failing (not
# skipping) when Chrome or chromedriver is missing. `make check` runs them too, skipping
# them when there is no Chrome.
.PHONY: e2e
e2e:
	driver="$$(tools/e2e/chromedriver.sh)" && KN_E2E_REQUIRED=1 KN_CHROMEDRIVER="$$driver" \
	  cargo test --quiet -p keynote-cli --test viewer_e2e

# History visuals (docs/HISTORY.md), drawn from docs/history/*.toml.
.PHONY: history-chart history-timelapse readme-matrix readme-matrix-check
history-chart:
	uv run -q --with matplotlib tools/history/progress_chart.py docs/media/progress.svg

# docs/media/timelapse.{mp4,gif,png} (needs ffmpeg; about 4 minutes).
history-timelapse: readme-matrix
	uv run -q --with matplotlib tools/history/timelapse.py docs/media

# README.md capability table between the capabilities markers.
readme-matrix:
	$(PYTHON) tools/history/readme_matrix.py README.md

readme-matrix-check:
	$(PYTHON) tools/history/readme_matrix.py --check README.md

# The desktop app (ADR 0018, docs/desktop.md): Tauri v2 around web/dist, its own cargo
# workspace in desktop/. `make check` runs only what needs no webkit2gtk (desktop-static:
# rustfmt, shellcheck, the host page's node tests). desktop-check and desktop need
# webkit2gtk 4.1 (Linux) and web/dist; scripts/desktop-docker.sh does all of it in Docker.
.PHONY: desktop-static desktop-frontend desktop-check desktop desktop-deny desktop-docker
TAURI ?= npx --yes @tauri-apps/cli@2.13.1

desktop-static:
	rustfmt --check --edition 2021 desktop/build.rs desktop/src/*.rs
	shellcheck scripts/build-desktop-frontend.sh scripts/desktop-*.sh scripts/collect-desktop-bundles.sh
	for f in desktop/frontend/*.js desktop/test/*.js; do node --check $$f || exit 1; done
	node --test --test-reporter=dot desktop/test/*.test.js

desktop-frontend:
	scripts/build-desktop-frontend.sh

desktop-check: desktop-frontend
	cd desktop && cargo fmt -- --check
	cd desktop && cargo clippy --locked --all-targets -- -D warnings
	cd desktop && cargo test --locked --quiet

# The installers for this OS into desktop/target/release/bundle/.
desktop: desktop-frontend
	cd desktop && $(TAURI) build

desktop-deny:
	cargo deny --manifest-path desktop/Cargo.toml check

desktop-docker:
	scripts/desktop-docker.sh all
