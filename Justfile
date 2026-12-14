# TL-Schema Explorer — Rust/gpui-kit build tasks.
# Replaces the Go version's Makefile; managed with `just` (justfile.systems).

default: check

# Runs the app (debug profile).
run *ARGS:
    cargo run -- {{ARGS}}

# Runs the app in release mode.
run-release *ARGS:
    cargo run --release -- {{ARGS}}

# Builds the app in release mode.
build:
    cargo build --release

# Runs all unit tests.
test:
    cargo test

# Checks with clippy (all targets, warnings fatal to keep the tree clean).
vet:
    cargo clippy --all-targets -- -D warnings

# Formats all sources.
fmt:
    cargo fmt --all

# Formats, vets and tests in one go.
check: fmt vet test

# Formats, vets and builds in release mode.
all: fmt vet build

# Cleans build artifacts.
clean:
    cargo clean
