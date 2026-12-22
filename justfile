set windows-shell := ["powershell.exe", "-NoLogo", "-Command"]

# List the recipes
default:
    @just --list

# Build the binary for this machine into ./target/release
build:
    cargo build --release --locked

# Run the debug build with the given arguments, e.g. `just run init bash`
run *args:
    @cargo run --quiet --locked -- {{ args }}

# Install the binary for this machine
install:
    cargo install --locked --path .

# Format the code
fmt:
    cargo fmt

# Check the formatting and run the linter
lint:
    cargo fmt --check
    cargo clippy --locked --all-targets -- -D warnings

# Run the linter and the tests
test: lint
    cargo test --locked

# Remove the build output
clean:
    cargo clean

# Regenerate CREDITS
credits:
    cargo about generate about.hbs -o CREDITS

# Tag the version in Cargo.toml and push it to start the release workflow
release:
    #!/usr/bin/env bash
    set -euo pipefail
    tag=v$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml)
    git checkout main
    git tag -a "$tag" -m "$tag"
    git push origin "$tag"
