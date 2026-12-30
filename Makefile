# One entry point for every gate. `make check` is what the hooks run.
PYTHON ?= /usr/bin/python3
export CARGO_INCREMENTAL = 0
export CARGO_PROFILE_DEV_DEBUG = 0
export CARGO_PROFILE_TEST_DEBUG = 0

.PHONY: check fmt lint lint-md lint-python lint-shell doc test test-python file-size deny corpus differential

check: fmt lint lint-md lint-python lint-shell file-size doc test test-python readme-matrix-check

fmt:
	cargo fmt --all -- --check

lint:
	cargo clippy --workspace --all-targets -- -D warnings

lint-python:
	uvx --quiet ruff check scripts tools
	uvx --quiet ruff format --check scripts tools

lint-shell:
	shellcheck .githooks/pre-commit .githooks/pre-push tools/corpus/*.sh
	shellcheck -s sh install.sh scripts/package.sh

lint-md:
	uvx --quiet --from pymarkdownlnt pymarkdown -d md013,md024,md033 scan README.md AGENTS.md docs

# Rustdoc with warnings as errors; library crates have `missing_docs`.
doc:
	RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --workspace --quiet

test:
	cargo test --workspace --quiet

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

# Rendered slides vs Keynote's thumbnails (headless Chrome; about 15 minutes).
thumbs:
	cargo build --release -p keynote-cli
	cd corpus/libetonyek-test/testset/Keynote && ls -d */*.key | awk '{print $$0"\t"$$0}' | \
	  python3 $(CURDIR)/tools/thumbs/compare.py --kn $(CURDIR)/target/release/kn --markdown $(CURDIR)/reports/thumbnails.md -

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
