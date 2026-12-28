# Everything goes through make. `make help` says what there is.
.DEFAULT_GOAL := help
.PHONY: help setup build run print test lint film clean

help:
	@echo "make setup    once: fetches the crates"
	@echo "make build    builds target/release/charts"
	@echo "make run      the example page, live in this terminal. FILE=page.json for another"
	@echo "make print    the example page, printed like a line of text"
	@echo "make test     all checks that need no window. live.py needs Pillow"
	@echo "make test-ph  the same inside ph, which must be installed"
	@echo "make test-hover  whether that ph passes the pointer on. PH_BIN=/path/to/ph for another"
	@echo "make lint     clippy, and no warning is let through"
	@echo "make film     draws the film of the README anew. It needs Pillow"
	@echo "make clean    removes what was built"

setup:
	@cargo fetch --locked

build:
	@cargo build --release --locked

run: build
	@target/release/charts --live $(or $(FILE),examples/day.json)

print: build
	@target/release/charts < $(or $(FILE),examples/day.json)

test: build
	@cargo test --release --locked
	@python3 tests/live.py

.PHONY: test-ph
test-ph: build
	@python3 tests/in_ph.py

.PHONY: test-hover
test-hover: build
	@python3 tests/hover_in_ph.py

lint:
	@cargo clippy --release --locked --all-targets -- -D warnings

film: build
	@python3 docs/film.py

clean:
	@rm -rf target tmp/live tmp/film
