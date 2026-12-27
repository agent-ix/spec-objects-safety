# =============================================================================
# spec-objects-safety
# =============================================================================
# The types are defined once, in typespec/main.tsp, and emitted to JSON Schema
# by the official TypeSpec emitter. The tests are Rust: `cargo test` runs the
# Quire CLI over the fixture corpus. Node is used only to run the emitter and
# to install the pinned Quire CLI and upstream modules from npm.
# =============================================================================

CARGO ?= cargo

# The Quire CLI the tests run, built with a quire-rs ahead of the one it names:
# the endpoint tests of FR-012 need quire-rs FR-105.
QUIRE_CLI_REV := c831e652ec21cf0d15dcfb9856b80dcec3897984
QUIRE_RS_REV := 721ade58f61593df7cf92a15ef63964aea8f5df3
FCD_REV := ced6fc616ac2394c6494105d583f9f4e2d4e3c92
FCD_REPOSITORY ?= https://github.com/agent-ix/filament-core-data.git
FCD_DIR := tools/native
SEMANTIC_CORE_044_DIR := tools/semantic-core-044
SEMANTIC_CORE_044_REV := 5a665fc572cc7eef349946d0a0f98be75f1b1065
NATIVE_BIN := tools/native-bin
MODULE_PACKAGE := $(NATIVE_BIN)/bin/module-package

# The Security module at a commit: no release declares a control's `status` or
# `validity_interval` (FR-012).
SECURITY_MODULE_REV := 47e777f4e6f19c1a0dd9fead0f0ad84c5ca5db83

.PHONY: help
help:
	@echo "make install        - npm ci: the pinned TypeSpec compiler, emitter and semantic-core"
	@echo "make schemas        - emit spec_objects_safety/schemas/ from typespec/main.tsp"
	@echo "make schemas-check  - fail when the committed schemas differ from the source"
	@echo "make modules        - install the pinned Quire CLI and upstream modules into tools/"
	@echo "make test           - cargo test: strict Quire validation of the fixture corpus"
	@echo "make lint           - schemas-check, cargo fmt --check and clippy"
	@echo "make format         - cargo fmt"
	@echo "make ci             - everything CI runs"
	@echo "make pack           - npm pack --dry-run"
	@echo "make native-setup   - build the pinned native compiler and install its dependencies"
	@echo "make native-lower   - check native declarations and samples"
	@echo "make clean          - remove installed tools and build output"

.PHONY: install
install:
	npm ci --no-audit --no-fund

.PHONY: schemas
schemas:
	node scripts/generate-schemas.mjs

.PHONY: schemas-check
schemas-check:
	node scripts/generate-schemas.mjs --check

.PHONY: modules
modules:
	npm ci --prefix tools --no-audit --no-fund
	rm -rf tools/spec-objects-security
	git init -q tools/spec-objects-security
	git -C tools/spec-objects-security fetch -q --depth 1 https://github.com/agent-ix/spec-objects-security $(SECURITY_MODULE_REV)
	git -C tools/spec-objects-security checkout -q FETCH_HEAD
	cp -R tools/spec-objects-security/spec_objects_security tools/node_modules/@agent-ix/spec-objects-security
	rm -rf tools/quire-rs
	git init -q tools/quire-rs
	git -C tools/quire-rs fetch -q --depth 1 https://github.com/agent-ix/quire-rs $(QUIRE_RS_REV)
	git -C tools/quire-rs checkout -q FETCH_HEAD
	$(CARGO) install --force --git https://github.com/agent-ix/quire-cli --rev $(QUIRE_CLI_REV) --root tools/quire-cli \
		--config "patch.'https://github.com/agent-ix/quire-rs'.quire-rs.path='$(CURDIR)/tools/quire-rs'" quire-cli

.PHONY: native-compiler
native-compiler:
	test -d $(FCD_DIR)/.git || git init --quiet $(FCD_DIR)
	git -C $(FCD_DIR) fetch --quiet --depth 1 $(FCD_REPOSITORY) $(FCD_REV)
	git -C $(FCD_DIR) checkout --quiet --detach $(FCD_REV)
	cd $(FCD_DIR) && CARGO_NET_OFFLINE=false CARGO_TARGET_DIR=target $(CARGO) install --locked \
		--path crates/semantic-compiler --root $(CURDIR)/$(NATIVE_BIN)

.PHONY: native-semantic-core-044
native-semantic-core-044:
	test -d $(SEMANTIC_CORE_044_DIR)/.git || git init --quiet $(SEMANTIC_CORE_044_DIR)
	git -C $(SEMANTIC_CORE_044_DIR) fetch --quiet --depth 1 $(FCD_REPOSITORY) $(SEMANTIC_CORE_044_REV)
	git -C $(SEMANTIC_CORE_044_DIR) checkout --quiet --detach $(SEMANTIC_CORE_044_REV)

.PHONY: native-setup
native-setup: install modules native-compiler native-semantic-core-044
	cd $(FCD_DIR) && pnpm install --frozen-lockfile
	cd $(FCD_DIR) && poetry env use python3.13 && poetry install
	cd $(FCD_DIR) && CARGO_NET_OFFLINE=false $(CARGO) fetch --locked --manifest-path crates/module-dataclass/Cargo.toml

.PHONY: native-lower
native-lower: install modules native-compiler native-semantic-core-044
	$(MODULE_PACKAGE) check --repository . --module spec_objects_safety

.PHONY: test
test:
	$(CARGO) test --locked

.PHONY: lint
lint: schemas-check
	$(CARGO) fmt --all --check
	$(CARGO) clippy --locked --workspace --all-targets -- -D warnings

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
	rm -rf node_modules tools/node_modules tools/quire-cli tools/quire-rs tools/spec-objects-security target $(FCD_DIR) $(SEMANTIC_CORE_044_DIR) $(NATIVE_BIN)
