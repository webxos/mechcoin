# Mechcoin Reproducible Builder
# Copyright (c) 2026 webxos — MIT License

FROM rust:1.82-bookworm AS builder

WORKDIR /build

# Install system deps for reproducible builds
RUN apt-get update && apt-get install -y --no-install-recommends \
    build-essential \
    pkg-config \
    libssl-dev \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

# Copy source
COPY Cargo.toml Cargo.lock* ./
COPY src ./src
COPY genesis.json ./
COPY WHITEPAPER.md README.md LICENSE ./

# Build release binary
RUN cargo build --release --bin mechcoind

# Minimal runtime stage
FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /build/target/release/mechcoind /usr/local/bin/mechcoind
COPY --from=builder /build/genesis.json /etc/mechcoin/genesis.json

# Output directory for verification
VOLUME /out

ENTRYPOINT ["/usr/local/bin/mechcoind"]
CMD ["--help"]
