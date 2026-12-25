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
# Native declaration packages (FR-028). `make native-setup` builds the packing
# tool from filament-core-data at FCD_REV.
FCD_REV := ced6fc616ac2394c6494105d583f9f4e2d4e3c92
FCD_REPOSITORY ?= https://github.com/agent-ix/filament-core-data.git
FCD_DIR := tools/native
NATIVE_BIN := tools/native-bin
MODULE_PACKAGE := $(NATIVE_BIN)/bin/module-package
NATIVE_PACKAGE := @agent-ix/spec-artifacts-process
NATIVE_REGISTRY ?= https://registry.npmjs.org/
NATIVE_WORK := dist/native-work
NATIVE_OUT := dist/native
# The Quire CLI the tests run, built from this quire-cli commit; it moves to the
# published version in the project's release.
QUIRE_CLI_REV := 278d8f64ab6e098f965bbcd699cfe74e06810f2e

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
	@echo "make native-setup   - build the packing tool from filament-core-data at FCD_REV and install its tools"
	@echo "make native-lower   - check the native declarations and their samples"
	@echo "make native         - build and verify native packages from the working tree into dist/native/"
	@echo "make native-check   - the same from the published RELEASE_VERSION=X.Y.Z"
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

# The packing tool and the generator it runs. Needs Git and Rust only.
.PHONY: native-compiler
native-compiler:
	test -d $(FCD_DIR)/.git || git init --quiet $(FCD_DIR)
	git -C $(FCD_DIR) fetch --quiet --depth 1 $(FCD_REPOSITORY) $(FCD_REV)
	git -C $(FCD_DIR) checkout --quiet --detach $(FCD_REV)
	cd $(FCD_DIR) && CARGO_NET_OFFLINE=false CARGO_TARGET_DIR=target $(CARGO) install --locked \
		--path crates/semantic-compiler --root $(CURDIR)/$(NATIVE_BIN)

# Packing also needs the compiler's locked Node and Python tools, and the
# presence codec's crates.
.PHONY: native-setup
native-setup: install native-compiler
	cd $(FCD_DIR) && pnpm install --frozen-lockfile
	cd $(FCD_DIR) && poetry env use python3.13 && poetry install
	cd $(FCD_DIR) && CARGO_NET_OFFLINE=false $(CARGO) fetch --locked --manifest-path crates/module-dataclass/Cargo.toml

.PHONY: native-lower
native-lower: install native-compiler
	$(MODULE_PACKAGE) check --repository . --module spec_artifacts_process

# The codec wheel and the npm archive of one run.
.PHONY: native-work
native-work:
	rm -rf $(NATIVE_WORK) $(NATIVE_OUT)
	mkdir -p $(NATIVE_WORK)/npm
	$(MODULE_PACKAGE) codec --out $(NATIVE_WORK)/codec

.PHONY: native
native: install native-work
	npm pack --pack-destination $(NATIVE_WORK)/npm
	$(MODULE_PACKAGE) build --repository . --archive $(NATIVE_WORK)/npm/*.tgz \
		--codec $(NATIVE_WORK)/codec/*.whl --out $(NATIVE_OUT)
	$(MODULE_PACKAGE) verify --repository . --archive $(NATIVE_WORK)/npm/*.tgz \
		--codec $(NATIVE_WORK)/codec/*.whl --bundle $(NATIVE_OUT)

# The checkout must be at the commit that RELEASE_VERSION was published from.
.PHONY: native-check
native-check: install native-work
	test -n "$(RELEASE_VERSION)"
	npm view $(NATIVE_PACKAGE)@$(RELEASE_VERSION) --json \
		--@agent-ix:registry=$(NATIVE_REGISTRY) > $(NATIVE_WORK)/registry.json
	npm pack $(NATIVE_PACKAGE)@$(RELEASE_VERSION) --pack-destination $(NATIVE_WORK)/npm \
		--@agent-ix:registry=$(NATIVE_REGISTRY)
	$(MODULE_PACKAGE) build --repository . --archive $(NATIVE_WORK)/npm/*.tgz \
		--registry $(NATIVE_WORK)/registry.json --codec $(NATIVE_WORK)/codec/*.whl --out $(NATIVE_OUT)
	$(MODULE_PACKAGE) verify --repository . --archive $(NATIVE_WORK)/npm/*.tgz \
		--registry $(NATIVE_WORK)/registry.json --codec $(NATIVE_WORK)/codec/*.whl --bundle $(NATIVE_OUT)

.PHONY: ci
ci: install modules lint test native-lower

.PHONY: pack
pack:
	npm pack --dry-run

.PHONY: clean
clean:
	rm -rf $(SEMANTIC_DIR)/node_modules tools/node_modules tools/quire-cli target dist $(FCD_DIR) $(NATIVE_BIN)
