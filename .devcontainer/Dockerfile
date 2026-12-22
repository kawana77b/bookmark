FROM mcr.microsoft.com/devcontainers/rust:2-1-trixie AS base

# Build cargo-about in a separate stage to keep the build cache out of the final image
FROM base AS tools
RUN cargo install --locked --root /out --features cli cargo-about@0.9.3

FROM base
# fish is used to test its shell functions
RUN apt-get update \
    && apt-get install -y --no-install-recommends \
        fish \
        just \
        peco \
    && rm -rf /var/lib/apt/lists/*
COPY --from=tools /out/bin/ /usr/local/bin/
