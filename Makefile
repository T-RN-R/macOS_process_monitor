.PHONY: build sign clean

# Build the project
build:
	cargo build --release

# Sign the binary with entitlements
sign: build
	@echo "Signing binary with entitlements..."
	@if [ -f "target/release/process_monitor" ]; then \
		codesign --force --options runtime --entitlements entitlements.plist --sign - target/release/process_monitor; \
		echo "Binary signed successfully!"; \
	else \
		echo "Error: Binary not found. Run 'make build' first."; \
		exit 1; \
	fi

# Clean build artifacts
clean:
	cargo clean
	rm -f target/release/process_monitor

# Build and sign in one command
all: build sign

# Show help
help:
	@echo "Available targets:"
	@echo "  build  - Build the Rust project"
	@echo "  sign   - Sign the binary with entitlements"
	@echo "  clean  - Clean build artifacts"
	@echo "  all    - Build and sign (default)"
	@echo "  help   - Show this help message"
