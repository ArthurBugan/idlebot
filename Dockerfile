FROM rust:1.97.1 AS builder

# Build essentials for any C-based build scripts (zstd/lz4/openssl, etc.).
RUN apt-get update \
    && apt-get install -y --no-install-recommends \
        build-essential pkg-config libssl-dev ca-certificates python3 \
    && rm -rf /var/lib/apt/lists/*

# wasm target + the wasm-bindgen CLI pinned to the version in Cargo.lock
# (the CLI version must exactly match the wasm-bindgen crate version).
RUN rustup target add wasm32-unknown-unknown \
    && cargo install wasm-bindgen-cli --version 0.2.130

ARG BINARYEN_VERSION=version_134.a
RUN arch="$(uname -m)" \
    && curl -fsSL "https://github.com/WebAssembly/binaryen/releases/download/${BINARYEN_VERSION}/binaryen-${BINARYEN_VERSION}-${arch}-linux.tar.gz" \
        | tar -xz -C /opt \
    && ln -s /opt/binaryen-${BINARYEN_VERSION}/bin/wasm-opt /usr/local/bin/wasm-opt

WORKDIR /app

# Copy the whole workspace (only the client bin is built, so the other
# crates' heavy deps are never compiled).
COPY . .

# Docker VMs ship ~8 GB of RAM and the fat-LTO finisher over the Bevy app
# needs more than that — the final rustc gets SIGKILLed ("cannot allocate
# memory") right after its 360 s dependency pass. Thin LTO keeps the
# cross-crate dead-code elimination the wasm size depends on while
# streaming per-module bitcode across worker threads, so peak RSS stays
# within the VM. Env override so the local `cargo build --release`
# profile in Cargo.toml stays untouched.
ENV CARGO_PROFILE_RELEASE_LTO=thin
ENV CARGO_PROFILE_RELEASE_OPT_LEVEL=z
ENV CARGO_PROFILE_RELEASE_STRIP=debuginfo

# Build the release wasm and generate the web bundle into /app/dist.
RUN cargo build -p idlecore-client --bin idlecore-client \
        --target wasm32-unknown-unknown --release \
    && mkdir -p dist \
    && wasm-bindgen target/wasm32-unknown-unknown/release/idlecore-client.wasm \
        --out-dir dist --target web --out-name idlecore_client \
    && wasm-opt -Oz --strip-debug --strip-producers \
        --enable-bulk-memory --enable-nontrapping-float-to-int --enable-sign-ext \
        --enable-mutable-globals --enable-reference-types --enable-multivalue \
        -o dist/idlecore_client_bg.wasm dist/idlecore_client_bg.wasm \
    && python3 docker/pick_assets.py crates/idlecore-client/src crates/idlecore-client/assets dist \
    && cp docker/index.html dist/index.html

# ---------------------------------------------------------------------------
# Stage 2 — serve the static bundle with Bun
# ---------------------------------------------------------------------------
FROM oven/bun:latest

WORKDIR /app
COPY --from=builder /app/dist ./public
COPY docker/server.ts ./server.ts
COPY docker/steam.ts ./steam.ts
COPY docker/precompress.ts ./precompress.ts

# Serve the wasm/assets compressed (Accept-Encoding: br/gz) — shrinks the
# download ~60-70% without touching the build. Bun.serve serves the
# precompressed siblings; server.ts picks them up.
RUN bun run precompress.ts public

EXPOSE 3012
CMD ["bun", "run", "server.ts"]
