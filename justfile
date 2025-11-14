default:
    @just --list

build:
    cargo build

build-release:
    cargo build --release

check:
    cargo check --all-features

run:
    cargo run

run-debug:
    RUST_LOG=debug cargo run

fmt:
    cargo fmt

fmt-check:
    cargo fmt --all -- --check

clippy:
    cargo clippy --all-targets --all-features -- -D warnings

clean:
    cargo clean

check-all: fmt-check clippy check
    @echo "All checks passed!"

build-run: build
    cargo run

update:
    cargo update

info:
    @echo "Project: mcp-wingspan"
    @grep "^version" Cargo.toml || echo "Version: 0.1.0"
    @cargo --version
    @rustc --version

watch:
    cargo watch -x check

watch-run:
    cargo watch -x run
