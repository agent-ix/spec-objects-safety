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
	rm -rf node_modules tools/node_modules tools/quire-cli tools/quire-rs tools/spec-objects-security target
