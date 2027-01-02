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
	@echo "make test-all  all of these and lint, the timed ones last and alone. For a merge"
	@echo "make lint     clippy and the format, and no warning is let through"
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

# Everything that the project has. Each file in tests/ is run here or stands in OTHERS, and one that is in neither makes it fail.
#   ph.py, screen.py  play the terminal for the others and check nothing themselves
# cargo test finds the Rust ones itself. The 3 in Python measure time or the processor, so each has the Mac for itself.
# make film isn't in it, since it writes docs/film.webp anew.
JOBS := 4
SIDE := files lint rust
TIMED := live in_ph hover_in_ph
OTHERS := ph.py screen.py
RESULTS := $(CURDIR)/tmp/test-all
RUN_files = for f in $$(ls tests | grep -v -e __pycache__ -e "\.rs$$"); do case " $(OTHERS) $(TIMED:%=%.py) " in *" $$f "*) ;; *) echo "FAIL tests/$$f is no part of make test-all and has no reason"; exit 1;; esac; done; echo "each file in tests/ has its place"
RUN_lint = $(MAKE) lint
RUN_rust = cargo test --release --locked

# python3 may be a script that looks up its version at each start, as with pyenv, so the real one is looked up once.
.PHONY: test-all
test-all: build
	@py=$$(python3 -c 'import sys; print(sys.executable)'); rm -rf "$(RESULTS)"; mkdir -p "$(RESULTS)"; \
	$(if $(SIDE),$(MAKE) -s -j $(JOBS) PY="$$py" $(SIDE:%=part-%);) $(if $(TIMED),$(MAKE) -s -j 1 PY="$$py" $(TIMED:%=part-%);) \
	good=0 bad=0 none=0 worst=0; \
	for p in $(SIDE) $(TIMED); do code=$$(cat "$(RESULTS)/$$p.code" 2>/dev/null); \
	  case $$code in 0) good=$$((good + 1));; "") none=$$((none + 1)); echo "$$p did not run";; *) bad=$$((bad + 1)); [ $$code -gt $$worst ] && worst=$$code;; esac; done; \
	[ $$none = 0 ] || [ $$worst != 0 ] || worst=1; \
	count() { cat "$(RESULTS)"/*.log | grep -cE "$$1"; }; \
	echo "test-all: $$good parts passed, $$bad failed, $$none did not run. $$(count '^ok |^test .*\.\.\. ok$$') checks are ok, $$(count '^FAIL |^test .*\.\.\. FAILED$$') wrong, $$(count '^test .*\.\.\. ignored') left out"; exit $$worst

# One part, which is the file of its name in tests/ if nothing else is said above. What it says goes into a file, and all of it is shown if it fails. One that says nothing has checked nothing, so it fails too.
part-%:
	@( $(or $(RUN_$*),"$(PY)" tests/$*.py) ) > "$(RESULTS)/$*.log" 2>&1; code=$$?; [ $$code != 0 ] || grep -q . "$(RESULTS)/$*.log" || { echo "it said nothing" > "$(RESULTS)/$*.log"; code=1; }; [ $$code = 0 ] && echo "passed  $*" || { echo "FAILED  $*, with $$code:"; cat "$(RESULTS)/$*.log"; }; echo $$code > "$(RESULTS)/$*.code"

lint:
	@cargo clippy --release --locked --all-targets -- -D warnings
	@cargo fmt --check

film: build
	@python3 docs/film.py

clean:
	@rm -rf target tmp/live tmp/film
