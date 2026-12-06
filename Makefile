fmt-check:
	cargo fmt --check

lint:
	cargo clippy --all-targets --all-features -- -D warnings

test:
	cargo test --locked --all-features

deny:
	cargo deny check

check: fmt-check lint test deny

build:
	cargo build --locked --all-features

install:
	cargo install --locked --path .