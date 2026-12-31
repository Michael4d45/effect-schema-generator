# effect-schema-generator

This Cargo workspace generates TypeScript interfaces and Effect schemas from Spatie Laravel Data classes and Rust DTOs. Both frontends use the same TypeScript writer.

## Packages

| Distro | Path | Who consumes it |
|---|---|---|
| npm `@michael4d45/effect-schema-generator` | `js/` | Vite, `effect-schema`, `effect-schema-rust`, CI |
| Composer `michael4d45/effect-schema-generator` | `php/` (root `composer.json` for Packagist) | `#[Optional]` attributes + Artisan wrapper |
| Cargo `effect-schema-generator` | crate root | PHP CLI `effect-schema` |
| Cargo [`effect-schema-rust`](crates/effect-schema-rust) | `crates/effect-schema-rust/` | Rust CLI `effect-schema-rust` |
| Cargo [`effect-schema-core`](crates/effect-schema-core) | `crates/effect-schema-core/` | Shared model, transformers and writer |

Both PHP and Rust apps can install `@michael4d45/effect-schema-generator` via npm to run `effect-schema` or `effect-schema-rust` without booting Laravel or installing Cargo. To build locally from source instead, run `cargo build --locked -p effect-schema-rust` and `target/debug/effect-schema-rust transform --config effect-schema.toml`. See the [Rust configuration and example](crates/effect-schema-rust/README.md).

## Test the workspace and build both CLIs

```bash
cargo test --workspace --locked
cargo build --release --locked -p effect-schema-generator -p effect-schema-rust
./target/release/effect-schema transform --config effect-schema.toml
./target/release/effect-schema-rust transform --config crates/effect-schema-rust/effect-schema.toml
```

Musl (Alpine / static Linux):

```bash
rustup target add x86_64-unknown-linux-musl aarch64-unknown-linux-musl
# see scripts/build-npm-binaries.sh
```

## Publish

GitHub Actions (`.github/workflows/release.yml`) builds platform binaries for both `effect-schema` and `effect-schema-rust`, copies them into `js/binaries/`, and `npm publish`s `@michael4d45/effect-schema-generator` via npm Trusted Publishing (OIDC). Configure the trusted publisher on that npm package for repo `Michael4d45/effect-schema-generator` and workflow `release.yml`.

Choose a fresh version and update Cargo.toml, js/package.json, the platform manifests under js/npm-packages, and both lockfiles. Commit the changes and wait for CI to pass. From that commit, run the following with Python 3.11 or later.

```bash
tag=$(python3 scripts/check-release.py) &&
  git tag "$tag" &&
  git push origin "refs/tags/$tag"
```

Packagist can publish the Composer package as soon as the tag is pushed, even if npm publishing fails. Rerun the original workflow for a transient failure. If the code needs a fix, publish a new patch version. Never move or delete a published tag.
