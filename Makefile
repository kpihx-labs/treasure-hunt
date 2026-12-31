.PHONY: help check install push tag push-tags release

VERSION := $(shell cargo metadata --no-deps --format-version 1 | jq -r '.packages[0].version')
TAG := v$(VERSION)
PORT ?= 8000
TEST_GUARD ?= $(HOME)/.agents/skills/k-agy/scripts/test-guard.sh

help:
	@printf '%s\n' \
	  'make check       Format, lint, test, release-build, and smoke-test' \
	  'make web         Build the static browser frontend into target/web' \
	  'make serve       Build and serve the frontend on loopback' \
	  'make install     Install the native treasure-hunt binary through Cargo' \
	  'make push        Push main to GitLab first, then GitHub' \
	  'make tag         Create the current version tag' \
	  'make push-tags   Push only the current version tag' \
	  'make release     Check, push, tag, and push the current tag'

check:
	cargo fmt --check
	cargo clippy --all-targets --all-features -- -D warnings
	cargo clippy --locked --lib --target wasm32-unknown-unknown -- -D warnings
	@if [ -x "$(TEST_GUARD)" ]; then \
		"$(TEST_GUARD)" cargo test --all-targets --all-features; \
	else cargo test --all-targets --all-features; fi
	cargo build --release --locked
	python3 scripts/prove-tui.py
	cargo run --locked -- --help
	cargo run --locked -- --version
	cargo run --locked -- --validate-config config/presets/*.json

install: check
	cargo install --path . --force --locked

push:
	git push gitlab main
	git push github main

tag:
	git rev-parse --verify "refs/tags/$(TAG)" >/dev/null 2>&1 || git tag -a "$(TAG)" -m "Release $(TAG)"

push-tags:
	git push gitlab "refs/tags/$(TAG)"
	git push github "refs/tags/$(TAG)"

release: check push tag push-tags

.PHONY: web serve
web:
	./scripts/build-web.sh

serve: web
	exec python3 scripts/serve-web.py --port "$(PORT)" --directory target/web
