set windows-shell := ["powershell.exe", "-NoLogo", "-Command"]

# List the recipes
default:
    @just --list

# Build the binary for this machine into ./target/release
build:
    cargo build --release --locked

# Install the binary for this machine
install:
    cargo install --locked --path .

# Run the linter and the tests
test:
    cargo fmt --check
    cargo clippy --locked --all-targets -- -D warnings
    cargo test --locked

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
