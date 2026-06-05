# blog-cli — build the `blog` binary and thin wrappers for embedded markdown tools.
# Usage: make <target>
# Prose/publish workflows belong in the Rust CLI (future backend/adapter), not here.

CARGO ?= cargo
# This Makefile lives in blog-cli; override if you symlink it elsewhere.
BLOG_CLI_DIR ?= .
BLOG ?= blog

.PHONY: help build release check fmt clippy test clean install run-help md-validate md-format md-lint md-links

# Default
help:
	@echo "blog-cli ($(BLOG_CLI_DIR)):"
	@echo "  make build       $(CARGO) build --manifest-path $(BLOG_CLI_DIR)/Cargo.toml"
	@echo "  make release     $(CARGO) build --release --manifest-path $(BLOG_CLI_DIR)/Cargo.toml"
	@echo "  make check       $(CARGO) check --manifest-path $(BLOG_CLI_DIR)/Cargo.toml"
	@echo "  make test        $(CARGO) test --manifest-path $(BLOG_CLI_DIR)/Cargo.toml"
	@echo "  make fmt         $(CARGO) fmt --manifest-path $(BLOG_CLI_DIR)/Cargo.toml"
	@echo "  make clippy      $(CARGO) clippy --manifest-path $(BLOG_CLI_DIR)/Cargo.toml -- -D warnings"
	@echo "  make clean       $(CARGO) clean --manifest-path $(BLOG_CLI_DIR)/Cargo.toml"
	@echo "  make install     $(CARGO) install --path $(BLOG_CLI_DIR)"
	@echo "  make run-help    $(CARGO) run --manifest-path $(BLOG_CLI_DIR)/Cargo.toml -- --help"
	@echo "  make md-validate     $(BLOG) validate (run from your blog content repo root)"
	@echo "  make md-format       $(BLOG) format (embedded mdlint formatter)"
	@echo "  make md-lint         $(BLOG) validate --no-lychee"
	@echo "  make md-links        $(BLOG) validate --no-mdlint"

build:
	$(CARGO) build --manifest-path $(BLOG_CLI_DIR)/Cargo.toml

release:
	$(CARGO) build --release --manifest-path $(BLOG_CLI_DIR)/Cargo.toml

check:
	$(CARGO) check --manifest-path $(BLOG_CLI_DIR)/Cargo.toml

test:
	$(CARGO) test --manifest-path $(BLOG_CLI_DIR)/Cargo.toml

fmt:
	$(CARGO) fmt --manifest-path $(BLOG_CLI_DIR)/Cargo.toml

clippy:
	$(CARGO) clippy --manifest-path $(BLOG_CLI_DIR)/Cargo.toml -- -D warnings

clean:
	$(CARGO) clean --manifest-path $(BLOG_CLI_DIR)/Cargo.toml

install:
	$(CARGO) install --path $(BLOG_CLI_DIR)

run-help:
	$(CARGO) run --manifest-path $(BLOG_CLI_DIR)/Cargo.toml -- --help

# --- Markdown (embedded in `blog validate`) — see docs/tooling/markdown.md ---

md-validate:
	$(BLOG) validate

md-format:
	$(BLOG) format

md-lint:
	$(BLOG) validate --no-lychee

md-links:
	$(BLOG) validate --no-mdlint
