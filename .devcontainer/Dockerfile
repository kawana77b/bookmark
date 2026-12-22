FROM mcr.microsoft.com/devcontainers/rust:2-1-trixie AS base

# Build cargo-about in a separate stage to keep the build cache out of the final image
FROM base AS tools
RUN cargo install --locked --features cli --root /out cargo-about@0.9.3

FROM base
# Cross compilers used by .goreleaser.yaml, and fish to test its shell functions
RUN apt-get update \
    && apt-get install -y --no-install-recommends \
        fish \
        gcc-aarch64-linux-gnu \
        gcc-mingw-w64-x86-64 \
        libc6-dev-arm64-cross \
        peco \
    && rm -rf /var/lib/apt/lists/*
COPY --from=goreleaser/goreleaser:v2.20.6 /usr/bin/goreleaser /usr/local/bin/
COPY --from=tools /out/bin/ /usr/local/bin/
