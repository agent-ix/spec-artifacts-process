# =============================================================================
# spec-artifacts-process
# =============================================================================
# The semantic data models are defined once, in spec_artifacts_process/semantic/
# main.tsp, and emitted to JSON Schema by the official TypeSpec emitter (that
# directory is its own npm project). The tests are Rust: `cargo test` runs the
# Quire CLI over the fixture corpus. Node is used only to run the emitter and
# to install the pinned upstream modules from npm. Cargo builds the Quire CLI
# from a pinned quire-cli commit.
# =============================================================================

CARGO ?= cargo
SEMANTIC_DIR = spec_artifacts_process/semantic
# The Quire CLI the tests run, built from this quire-cli commit; it moves to the
# published version in the project's release.
QUIRE_CLI_REV := 6ba31e1265a38a200bb2a3363309db475e5c2585

.PHONY: help
help:
	@echo "make install        - npm ci in $(SEMANTIC_DIR): the pinned TypeSpec compiler, emitter and semantic-core"
	@echo "make schemas        - emit spec_artifacts_process/schemas/ from $(SEMANTIC_DIR)/main.tsp"
	@echo "make schemas-check  - fail when the committed schemas differ from the source"
	@echo "make modules        - build the pinned Quire CLI and install the upstream modules into tools/"
	@echo "make test           - cargo test: strict Quire validation of the fixture corpus"
	@echo "make test-catalog-advice - exercise the opt-in Quoin catalog contract (see README)"
	@echo "make lint           - schemas-check, cargo fmt --check and clippy"
	@echo "make format         - cargo fmt"
	@echo "make ci             - everything CI runs"
	@echo "make pack           - npm pack --dry-run"
	@echo "make clean          - remove installed tools and build output"

.PHONY: install semantic-install
install semantic-install:
	cd $(SEMANTIC_DIR) && npm ci --no-audit --no-fund

.PHONY: schemas
schemas:
	cd $(SEMANTIC_DIR) && npm run --silent generate

.PHONY: schemas-check
schemas-check:
	cd $(SEMANTIC_DIR) && npm run --silent check

.PHONY: modules
modules:
	npm ci --prefix tools --no-audit --no-fund
	$(CARGO) install --locked --git https://github.com/agent-ix/quire-cli --rev $(QUIRE_CLI_REV) --root tools/quire-cli quire-cli

.PHONY: test
test:
	$(CARGO) test --locked

.PHONY: test-catalog-advice
test-catalog-advice:
	$(CARGO) test --locked -j 4 --test catalog_advice -- --ignored --test-threads=4

.PHONY: lint
lint: schemas-check
	$(CARGO) fmt --all --check
	$(CARGO) clippy --locked --all-targets -- -D warnings

.PHONY: format
format:
	$(CARGO) fmt --all

.PHONY: ci
ci: install modules lint test

.PHONY: pack
pack:
	npm pack --dry-run

.PHONY: clean
clean:
	rm -rf $(SEMANTIC_DIR)/node_modules tools/node_modules tools/quire-cli target
