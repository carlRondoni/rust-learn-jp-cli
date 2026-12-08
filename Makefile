.PHONY: run test fmt check install

run:
	cargo run

test:
	cargo test

fmt:
	cargo fmt

check:
	cargo fmt --check
	cargo clippy --all-targets -- -D warnings
	cargo test

install:
	cargo install --path .
