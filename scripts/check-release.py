"""Verify release metadata before building or publishing a tag (Python 3.11+)."""

import json
import sys
import tomllib
from pathlib import Path

root = Path(__file__).resolve().parents[1]
version = tomllib.loads((root / "Cargo.toml").read_text())["package"]["version"]
js = root / "js"
for manifest in [js / "package.json", js / "package-lock.json", *js.glob("npm-packages/*/package.json")]:
    actual = json.loads(manifest.read_text())["version"]
    if actual != version:
        sys.exit(f"{manifest.relative_to(root)} has version {actual}, expected {version}")

tag = f"v{version}"
if len(sys.argv) > 1 and sys.argv[1] != tag:
    sys.exit(f"Tag {sys.argv[1]} does not match {tag}")
print(tag)
