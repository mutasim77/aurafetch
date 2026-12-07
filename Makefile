.DEFAULT_GOAL := help
SHELL := /bin/sh
CARGO ?= cargo
PYTHON ?= python3
VERSION := $(shell sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -1)
REPO ?= mutasim77/aurafetch
TAP ?= mutasim77/aurafetch
TAP_URL ?= https://github.com/$(REPO)

.PHONY: help run preview watch details json themes art init wizard fmt lint test check build install uninstall screenshots brew-formula brew-style brew-audit release-check smoke brew-tap brew-trust brew-install brew-test clean

help: ## Show local commands
	@awk 'BEGIN {FS = ":.*## "} /^[a-zA-Z0-9_-]+:.*## / {printf "  %-18s %s\n", $$1, $$2}' $(MAKEFILE_LIST)

run: ## Run the default Mac overview (ARGS="--art orbit")
	$(CARGO) run --release --locked -- $(ARGS)

preview: ## Show deterministic sample data
	$(CARGO) run --release --locked -- --preview $(ARGS)

watch: ## Open the live terminal view
	$(CARGO) run --release --locked -- --watch $(ARGS)

details: ## Read GPU and displays too (slower)
	$(CARGO) run --release --locked -- --details $(ARGS)

json: ## Print machine-readable Mac information
	$(CARGO) run --release --locked -- --json

themes: ## List color themes
	$(CARGO) run --release --locked -- --list-themes

art: ## Show the built-in ASCII art gallery
	$(CARGO) run --release --locked -- --list-art

init: ## Write the default user config
	$(CARGO) run --release --locked -- --init

wizard: ## Open the interactive configuration wizard
	$(CARGO) run --release --locked -- --wizard

fmt: ## Format Rust source
	$(CARGO) fmt --all

lint: ## Run Clippy with warnings as errors
	$(CARGO) clippy --all-targets -- -D warnings

test: ## Run unit and snapshot tests
	$(CARGO) test --locked

check: ## Run formatting, linting, tests, and release build
	$(CARGO) fmt --all -- --check
	$(CARGO) clippy --all-targets -- -D warnings
	$(CARGO) test --locked
	$(CARGO) build --release --locked

build: ## Build optimized local binary
	$(CARGO) build --release --locked

install: ## Install to Cargo's bin directory
	$(CARGO) install --path . --locked

uninstall: ## Uninstall the Cargo-installed binary
	$(CARGO) uninstall aurafetch

smoke: build ## Check preview, art, completions, and Mac JSON
	$(PYTHON) scripts/smoke.py

screenshots: build ## Render the README terminal mockup PNGs
	$(PYTHON) docs/render_mockups.py
	$(PYTHON) docs/make-preview.py
	$(PYTHON) docs/make-banner.py

brew-formula: ## Generate Formula/aurafetch.rb after a tagged GitHub release
	$(PYTHON) scripts/generate_formula.py --repo $(REPO) --version $(VERSION)

brew-style: ## Check local formula style and Ruby syntax after generation
	brew style Formula/aurafetch.rb
	ruby -c Formula/aurafetch.rb

brew-tap: ## Tap this project repo, updating an older tap remote if needed
	brew tap --custom-remote $(TAP) $(TAP_URL)

brew-trust: ## Trust only the AuraFetch formula on Homebrew 7+
	brew trust --formula $(TAP)/aurafetch

brew-audit: ## Audit the formula by name after it is installed in a tap
	brew audit --formula --strict $(TAP)/aurafetch

brew-install: ## Install AuraFetch from the published tap
	brew install $(TAP)/aurafetch

brew-test: ## Run the tap formula's test
	brew test $(TAP)/aurafetch

release-check: check smoke screenshots ## Run release readiness checks without publishing
	$(CARGO) publish --dry-run --allow-dirty --locked
	$(PYTHON) scripts/check_name.py

clean: ## Remove Cargo build artifacts
	$(CARGO) clean
