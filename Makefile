VERSION := v0.0.7

# Settings to reduce the binary size (keep in sync with .goreleaser.yaml)
SIZE_FLAGS := -tags=sqlite_omit_load_extension,netgo,osusergo -gcflags=all=-l
build install: export CGO_CFLAGS = -Os

build:
	@go build $(SIZE_FLAGS) -o ./dist/

build-r:
	@goreleaser release --snapshot --clean

install:
	@go install $(SIZE_FLAGS) -ldflags="-s -w -extldflags=-static -X main.Version=$(VERSION)"

release:
	@git checkout main
	@git tag -a $(VERSION) -m "$(VERSION)"
	@git push --tags origin

credits:
	@gocredits . > CREDITS

test:
	@go test -v ./...

.PHONY: build build-r install release credits test
