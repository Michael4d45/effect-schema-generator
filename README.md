# effect-schema-generator

Native generator for TypeScript / Effect schemas from Spatie Laravel Data classes. PHP source of truth: [Laravel-Effect-Generator](https://github.com/Michael4d45/Laravel-Effect-Generator).

## Packages

| Distro | Path | Who consumes it |
|---|---|---|
| npm `@michael4d45/effect-schema-generator` | `js/` | Vite, `npm run types:generate`, CI |
| Composer `michael4d45/effect-schema-generator` | `php/` (root `composer.json` for Packagist) | `#[Optional]` attributes + Artisan wrapper |
| Cargo `effect-schema-generator` | crate root | the `effect-schema` binary |

Apps should **generate types from npm**, not from `php artisan`, so Alpine Docker/CI and Lerd Vite do not boot Laravel (~0.9s) and do not need a sibling `cargo build`.

## Local binary

```bash
cargo test
cargo build --release
./target/release/effect-schema transform --config effect-schema.toml
```

Musl (Alpine / static Linux):

```bash
rustup target add x86_64-unknown-linux-musl aarch64-unknown-linux-musl
# see scripts/build-npm-binaries.sh
```

## Publish

GitHub Actions (`.github/workflows/release.yml`) builds platform binaries, copies them into `js/binaries/`, and `npm publish`s `@michael4d45/effect-schema-generator` via npm Trusted Publishing (OIDC). Configure the trusted publisher on that npm package for repo `Michael4d45/effect-schema-generator` and workflow `release.yml`.

Choose a fresh version and update Cargo.toml, js/package.json, the platform manifests under js/npm-packages, and both lockfiles. Commit the changes and wait for CI to pass. From that commit, run the following with Python 3.11 or later.

```bash
tag=$(python3 scripts/check-release.py) &&
  git tag "$tag" &&
  git push origin "refs/tags/$tag"
```

Packagist can publish the Composer package as soon as the tag is pushed, even if npm publishing fails. Rerun the original workflow for a transient failure. If the code needs a fix, publish a new patch version. Never move or delete a published tag.
