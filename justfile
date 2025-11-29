# MazeMaze Discord Bot - Just Commands

# Default recipe to display help
default:
    @just --list

# Build the project in development mode
build:
    cargo build

# Build the project in release mode
build-release:
    cargo build --release

# Run the bot in development mode
run:
    RUST_LOG=info cargo run

# Run the bot in release mode
run-release:
    RUST_LOG=info cargo run --release

# Run all tests
test:
    cargo test

# Run tests with output
test-verbose:
    cargo test -- --nocapture

# Run a specific test
test-one TEST:
    cargo test {{TEST}}

# Check code without building
check:
    cargo check

# Format code
fmt:
    cargo fmt

# Check code formatting
fmt-check:
    cargo fmt -- --check

# Run clippy lints
lint:
    cargo clippy -- -D warnings

# Run clippy with fixes
lint-fix:
    cargo clippy --fix --allow-dirty

# Clean build artifacts
clean:
    cargo clean

# Setup config from example
setup-config:
    @if [ ! -f config.yaml ]; then \
        cp config.example.yaml config.yaml; \
        echo "✅ Created config.yaml from config.example.yaml"; \
        echo "⚠️  Please edit config.yaml with your Discord token and channel ID"; \
    else \
        echo "❌ config.yaml already exists"; \
    fi

# Validate config file exists
check-config:
    @if [ -f config.yaml ]; then \
        echo "✅ config.yaml exists"; \
    else \
        echo "❌ config.yaml not found. Run 'just setup-config' first"; \
        exit 1; \
    fi

# Run the bot with config validation
start: check-config
    RUST_LOG=info cargo run --release

# Development workflow: format, lint, test, build
dev: fmt lint test build
    @echo "✅ Development checks passed"

# Full CI workflow
ci: fmt-check lint test build-release
    @echo "✅ CI checks passed"

# Watch and auto-rebuild on file changes (requires cargo-watch)
watch:
    cargo watch -x check -x test -x run

# Install cargo-watch for development
install-watch:
    cargo install cargo-watch

# Show project information
info:
    @echo "Project: MazeMaze Discord Bot"
    @echo "Language: Rust"
    @echo "Framework: Serenity"
    @echo ""
    @cargo --version
    @rustc --version

# Generate documentation
docs:
    cargo doc --no-deps --open

# Update dependencies
update:
    cargo update

# Check for outdated dependencies
outdated:
    cargo outdated

# Install cargo-outdated
install-outdated:
    cargo install cargo-outdated

# Run security audit (requires cargo-audit)
audit:
    cargo audit

# Install cargo-audit
install-audit:
    cargo install cargo-audit

# Complete setup for new developers
setup: install-watch install-audit setup-config
    @echo "✅ Development environment setup complete"
    @echo "📝 Next steps:"
    @echo "   1. Edit config.yaml with your Discord credentials"
    @echo "   2. Run 'just dev' to verify everything works"
    @echo "   3. Run 'just start' to launch the bot"
