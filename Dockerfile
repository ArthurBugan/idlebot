FROM rust:1.97.1 AS builder

RUN apt-get update \
    && apt-get install -y --no-install-recommends \
        build-essential pkg-config libssl-dev ca-certificates python3 \
    && rm -rf /var/lib/apt/lists/*

RUN rustup target add wasm32-unknown-unknown \
    && cargo install wasm-bindgen-cli --version 0.2.130

ARG BINARYEN_VERSION=version_134.a
RUN arch="$(uname -m)" \
    && curl -fsSL "https://github.com/WebAssembly/binaryen/releases/download/${BINARYEN_VERSION}/binaryen-${BINARYEN_VERSION}-${arch}-linux.tar.gz" \
        | tar -xz -C /opt \
    && ln -s /opt/binaryen-${BINARYEN_VERSION}/bin/wasm-opt /usr/local/bin/wasm-opt

WORKDIR /app

COPY . .

ENV CARGO_PROFILE_RELEASE_LTO=thin
ENV CARGO_PROFILE_RELEASE_OPT_LEVEL=z
ENV CARGO_PROFILE_RELEASE_STRIP=debuginfo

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

FROM oven/bun:latest

WORKDIR /app
COPY --from=builder /app/dist ./public
COPY docker/server.ts ./server.ts
COPY docker/steam.ts ./steam.ts
COPY docker/precompress.ts ./precompress.ts

RUN bun run precompress.ts public

EXPOSE 3012
CMD ["bun", "run", "server.ts"]
