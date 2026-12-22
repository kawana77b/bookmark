VERSION := v$(shell sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml)

build:
	@cargo build --release --locked

build-r:
	@goreleaser release --snapshot --clean

install:
	@cargo install --locked --path .

release:
	@git checkout main
	@git tag -a $(VERSION) -m "$(VERSION)"
	@git push --tags origin

credits:
	@cargo about generate about.hbs -o CREDITS

test:
	@cargo fmt --check
	@cargo clippy --locked --all-targets -- -D warnings
	@cargo test --locked

.PHONY: build build-r install release credits test
