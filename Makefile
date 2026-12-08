fmt-check:
	cargo fmt --check

lint:
	cargo clippy --all-targets --all-features -- -D warnings

test:
	cargo test --locked --all-features

dep-check:
	cargo deny check

check: fmt-check lint test dep-check

build:
	cargo build --locked --all-features

install:
	cargo install --locked --path .