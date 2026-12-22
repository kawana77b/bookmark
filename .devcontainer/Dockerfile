FROM mcr.microsoft.com/devcontainers/go:2-1.27-trixie AS base
# The base image pins the bundled Go. Allow switching to the version in go.mod
ENV GOTOOLCHAIN=auto

# Build the Go tools in a separate stage to keep root-owned caches out of the final image
FROM base AS tools
RUN GOBIN=/out go install github.com/Songmu/gocredits/cmd/gocredits@v1.1.0 \
    && GOBIN=/out go install github.com/peco/peco/cmd/peco@v0.6.0

FROM base
# Cross compilers used by .goreleaser.yaml, and fish to test its shell functions
RUN apt-get update \
    && apt-get install -y --no-install-recommends \
        fish \
        g++-aarch64-linux-gnu \
        g++-mingw-w64-x86-64 \
        gcc-aarch64-linux-gnu \
        gcc-mingw-w64-x86-64 \
    && rm -rf /var/lib/apt/lists/*
COPY --from=goreleaser/goreleaser:v2.20.6 /usr/bin/goreleaser /usr/local/bin/
COPY --from=tools /out/ /usr/local/bin/
