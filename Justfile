default: build

# Type-check the TSX and the Rust (workspace) code.
check:
	nsh check

# Build the app bundle for the host platform.
build:
	nsh build

# Run Rust unit tests and headless TSX tests.
test:
	nsh test

# Run the desktop app on Linux.
run:
	RUSTC_WRAPPER=/usr/bin/env nsh run --target linux --window-size 1100x800

# Package the desktop app for Linux.
package:
	nsh package --target linux

# Format Rust code.
fmt:
	cd ext/tl-schema-explorer-native && cargo fmt --all

# Lint Rust code.
lint:
	cd ext/tl-schema-explorer-native && cargo clippy --all-targets -- -D warnings

# Clean build artifacts.
clean:
	rm -rf .nsh target ext/tl-schema-explorer-native/target
