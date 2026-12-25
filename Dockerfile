# === Stage 1: UI Builder ===
FROM --platform=$BUILDPLATFORM node:22-slim AS ui-builder
WORKDIR /app/dashboard
COPY dashboard/package*.json ./
RUN npm ci
COPY dashboard/ .
RUN npm run build

# === Stage 2: Rust Builder ===
# We use Ubuntu 24.04 to get GLIBC 2.39+ (required by newest ORT binaries for __isoc23 symbols)
FROM ubuntu:24.04 AS builder

# Install build dependencies
RUN apt-get update && apt-get install -y \
    curl \
    build-essential \
    protobuf-compiler \
    cmake \
    clang \
    lld \
    pkg-config \
    libssl-dev \
    && rm -rf /var/lib/apt/lists/*

# Install Rust nightly
RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain nightly-2026-07-23
ENV PATH="/root/.cargo/bin:${PATH}"

WORKDIR /app

# Remove toolchain and cargo config to avoid conflicts with build environment
COPY . .
RUN rm -f rust-toolchain.toml .cargo/config.toml

# Copy built UI assets to correct location
COPY --from=ui-builder /app/dashboard/dist ./dashboard/dist

# Build Release (Core Server & CLI)
# We use clang++ as linker for better C++ compatibility with 'ort'
ARG TARGETARCH
ENV CC=clang
ENV CXX=clang++
RUN --mount=type=cache,target=/root/.cargo/registry \
    --mount=type=cache,target=/root/.cargo/git \
    ARCH="${TARGETARCH:-$(uname -m)}" && \
    if [ "$ARCH" = "amd64" ] || [ "$ARCH" = "x86_64" ]; then \
        export RUSTFLAGS="-C target-cpu=x86-64-v3 -C linker=clang++ -C link-arg=-fuse-ld=lld -C link-arg=-lstdc++"; \
    else \
        export RUSTFLAGS="-C linker=clang++ -C link-arg=-fuse-ld=lld -C link-arg=-lstdc++"; \
    fi && \
    cargo build --release --locked \
    -p hyperspace-server \
    -p hyperspace-cli \
    --no-default-features --features "nightly-simd s3-tiering"

# Strip binaries to reduce size
RUN strip target/release/hyperspace-server \
    target/release/hyperspace-cli

# === Stage 3: Runtime ===
FROM ubuntu:24.04
ARG VERSION=4.3.0

# Install runtime dependencies
RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    curl \
    openssl \
    libstdc++6 \
    libgomp1 \
    && rm -rf /var/lib/apt/lists/*

# Create a non-root user
RUN useradd -m -u 1001 -U -s /bin/sh -d /app hyperspace

WORKDIR /app

# Copy core binaries
COPY --from=builder /app/target/release/hyperspace-server /usr/local/bin/
COPY --from=builder /app/target/release/hyperspace-cli /usr/local/bin/

# Set up plugins directory and template configuration (plugins installed via Hyperspace Hub)
RUN mkdir -p /app/data /app/plugins
COPY --from=builder /app/plugins/plugins.toml.example /app/plugins/plugins.toml.example
RUN cp /app/plugins/plugins.toml.example /app/plugins/plugins.toml
RUN chown -R hyperspace:hyperspace /app

# Switch to non-root user
USER hyperspace

ENV RUST_LOG=info
ENV HS_DATA_DIR=/app/data
ENV HYPERSPACE_PLUGINS_DIR=/app/plugins
ENV HYPERSPACE_ENABLED_PLUGINS=embed,shield,git_ast,eco

# Label the image
LABEL org.opencontainers.image.source=https://github.com/YARlabs/hyperspace-db
LABEL org.opencontainers.image.version="${VERSION}"

# Expose ports
EXPOSE 50051
EXPOSE 50050

# An upgrade of old data or a long log replay may take a while before the first answer
HEALTHCHECK --interval=15s --timeout=5s --start-period=30m \
    CMD curl -fsS "http://127.0.0.1:${HS_HTTP_PORT:-50050}/health" || curl -fsSk "https://127.0.0.1:${HS_HTTP_PORT:-50050}/health"

CMD ["hyperspace-server"]
