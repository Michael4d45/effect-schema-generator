#!/usr/bin/env bash
set -euo pipefail

# Publish the wrapper package (native binaries are bundled under js/binaries/).
# Local: npm login. CI: Trusted Publisher OIDC (do not set NODE_AUTH_TOKEN).

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT/js"

for bin in effect-schema effect-schema-rust; do
    if [[ ! -x "binaries/linux-x64-musl/${bin}" ]]; then
        echo "linux-x64-musl/${bin} binary is required (Alpine CI / Docker Vite)." >&2
        echo "Run scripts/build-npm-binaries.sh first." >&2
        exit 1
    fi
done

npm publish --access public "$@"
