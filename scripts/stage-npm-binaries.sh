#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
PACKAGES="$ROOT/js/npm-packages"
BUNDLED="$ROOT/js/binaries"

stage() {
    local pkg="$1"
    local bin="$2"
    local src="$3"
    if [[ ! -f "$src" ]]; then
        echo "skip ${pkg}/${bin}: missing ${src}" >&2
        return 0
    fi
    local dest="$PACKAGES/${pkg}/${bin}"
    mkdir -p "$(dirname "$dest")" "$BUNDLED/${pkg}"
    cp "$src" "$dest"
    cp "$src" "$BUNDLED/${pkg}/${bin}"
    chmod +x "$dest" "$BUNDLED/${pkg}/${bin}"
    if command -v strip >/dev/null 2>&1; then
        strip "$dest" "$BUNDLED/${pkg}/${bin}" || true
    fi
    echo "staged ${pkg}/${bin} ($(wc -c < "$dest") bytes)"
}

for bin in effect-schema effect-schema-rust; do
    stage linux-x64-gnu "$bin" "$ROOT/target/release/${bin}"
    stage linux-x64-gnu "$bin" "$ROOT/target/x86_64-unknown-linux-gnu/release/${bin}"
    stage linux-x64-musl "$bin" "$ROOT/target/x86_64-unknown-linux-musl/release/${bin}"
    stage linux-arm64-gnu "$bin" "$ROOT/target/aarch64-unknown-linux-gnu/release/${bin}"
    stage linux-arm64-musl "$bin" "$ROOT/target/aarch64-unknown-linux-musl/release/${bin}"
    stage darwin-arm64 "$bin" "$ROOT/target/aarch64-apple-darwin/release/${bin}"
    stage darwin-x64 "$bin" "$ROOT/target/x86_64-apple-darwin/release/${bin}"
done
