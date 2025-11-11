# Justfile for mcp-wingspan
# Run commands with: just <recipe-name>

# Default recipe - show available commands
default:
    @just --list

# Build the project
build:
    cargo build

# Build in release mode
build-release:
    cargo build --release

# Check code without building
check:
    cargo check --all-features

# Run the project
run:
    cargo run

# Run with debug logging
run-debug:
    RUST_LOG=debug cargo run

# Format code
fmt:
    cargo fmt

# Check formatting
fmt-check:
    cargo fmt --all -- --check

# Run Clippy linter
clippy:
    cargo clippy --all-targets --all-features -- -D warnings

# Clean build artifacts
clean:
    cargo clean

# Run all checks (format, clippy, check)
check-all: fmt-check clippy check
    @echo "All checks passed!"

# Build and run
build-run: build
    cargo run

# Install dependencies
update:
    cargo update

# Show project info
info:
    @echo "Project: mcp-wingspan"
    @grep "^version" Cargo.toml || echo "Version: 0.1.0"
    @cargo --version
    @rustc --version

# Watch for changes and rebuild
watch:
    cargo watch -x check

# Watch and run on changes
watch-run:
    cargo watch -x run

