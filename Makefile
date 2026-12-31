.DEFAULT_GOAL := web
.PHONY: web tui check
PORT ?= 0
TUI_ARGS ?= --adventure config/presets/adventure-classic.json
TEST_GUARD ?= $(HOME)/.agents/skills/k-agy/scripts/test-guard.sh

web:
	./scripts/build-web.sh
	exec python3 scripts/serve-web.py --port "$(PORT)" --directory target/web $(WEB_ARGS)

tui:
	exec cargo run --release --locked -- $(TUI_ARGS)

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
	./scripts/build-web.sh
	@set -e; for file in web/*.js; do node --input-type=module --check < "$$file"; done
