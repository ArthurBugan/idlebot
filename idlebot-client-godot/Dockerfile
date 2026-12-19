# Web build of the IdleBot Godot client.
#
# Two stages:
#   1. builder — installs Godot 4.7.2 (matching the editor version the
#      project uses; the linux build matching the container arch so the
#      headless export runs natively on both x86 and arm64 hosts) plus the
#      web export templates, mirrors the asset symlinks' targets from the
#      shared sprite packs, and runs `--export-release` for the "Web"
#      preset in export_presets.cfg. Emits export_web/*.
#   2. serve — the Bun static server (docker/server.ts) serves the bundle
#      with brotli/gzip precompression and the COOP/COEP headers the Godot
#      web shell wants.
#
# Note: the exported game is WASM (arch-independent); only the export tool
# itself is arch-specific.
#
# Build/run from the REPO ROOT (assets must be in build context):
#   docker build -f idlebot-client-godot/Dockerfile -t idlebot-godot-web .
#   docker run --rm -p 3012:3012 idlebot-godot-web

# ---------------------------------------------------------------------------
# Stage 1 — export the Godot web bundle
# ---------------------------------------------------------------------------
FROM debian:bookworm-slim AS builder

ARG GODOT_VERSION=4.7.2-stable
ARG TARGETARCH

RUN apt-get update \
    && apt-get install -y --no-install-recommends \
        ca-certificates curl unzip \
    && rm -rf /var/lib/apt/lists/*

# Godot editor binary — pick the download artifact matching the container
# arch (amd64 -> x86_64, arm64 -> arm64).
RUN case "${TARGETARCH}" in \
        amd64) GODOT_ARCH=x86_64 ;; \
        arm64) GODOT_ARCH=arm64 ;; \
        *) echo "unsupported TARGETARCH: ${TARGETARCH}" && exit 1 ;; \
    esac \
    && curl -fL "https://github.com/godotengine/godot/releases/download/${GODOT_VERSION}/Godot_v${GODOT_VERSION}_linux.${GODOT_ARCH}.zip" \
        -o /tmp/godot.zip \
    && unzip -q /tmp/godot.zip -d /tmp/godot \
    && install -m 755 "/tmp/godot/Godot_v${GODOT_VERSION}_linux.${GODOT_ARCH}" /usr/local/bin/godot \
    && rm -rf /tmp/godot /tmp/godot.zip \
    && godot --version

# Export templates are arch-independent (they carry the per-platform
# binaries inside the .tpz).
# Run the arch-pointer before install: we have a subdir like
# /root/.local/share/godot/export_templates/4.7.2.stable/ (the version tag
# with dots, as Godot's official releases ship it, e.g. "4.7.2-stable" ->
# "4.7.2.stable").
RUN curl -fL "https://github.com/godotengine/godot/releases/download/${GODOT_VERSION}/Godot_v${GODOT_VERSION}_export_templates.tpz" \
        -o /tmp/templates.tpz \
    && unzip -q /tmp/templates.tpz -d /tmp/tpl \
    && GODOT_VER_DIR="$(echo "${GODOT_VERSION}" | sed 's/-stable$/.stable/')" \
    && mkdir -p "/root/.local/share/godot/export_templates/${GODOT_VER_DIR}" \
    && install /tmp/tpl/templates/* "/root/.local/share/godot/export_templates/${GODOT_VER_DIR}/" \
    && rm -rf /tmp/tpl /tmp/templates.tpz \
    && ls "/root/.local/share/godot/export_templates/${GODOT_VER_DIR}" | head -3

WORKDIR /project

# The repo-relative asset symlinks (assets/fonts, assets/models -> the
# shared sprite packs) are replaced with real directories inside the image,
# so the export packs the actual art.
COPY idlebot-client-godot/project.godot idlebot-client-godot/export_presets.cfg ./
COPY idlebot-client-godot/scenes ./scenes
COPY idlebot-client-godot/scripts ./scripts
COPY crates/idlecore-client/assets/fonts ./assets/fonts
COPY crates/idlecore-client/assets/models ./assets/models

# First import makes Godot generate .godot/ metadata (uid cache); the second
# command is the actual headless web export (the target dir must exist;
# Godot 4.7's exporter refuses to create it).
RUN mkdir -p export_web \
    && godot --headless --import . \
    && godot --headless --path . --export-release "Web" export_web/index.html \
    && ls -la export_web

# ---------------------------------------------------------------------------
# Stage 2 — serve the static bundle
# ---------------------------------------------------------------------------
FROM oven/bun:latest

WORKDIR /app
COPY --from=builder /project/export_web ./public
COPY docker/server.ts ./server.ts
COPY docker/precompress.ts ./precompress.ts

# Serve the bundle compressed (Accept-Encoding: br/gz).
RUN bun run precompress.ts public

EXPOSE 3012
CMD ["bun", "run", "server.ts"]
