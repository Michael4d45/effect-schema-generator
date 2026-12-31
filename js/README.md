# @michael4d45/effect-schema-generator

Generate TypeScript interfaces and Effect schemas from Spatie Laravel Data classes (`effect-schema`) and Rust DTOs (`effect-schema-rust`). Both CLIs are native Rust binaries bundled in this package alongside Node shims and Vite plugins.

## Install

```bash
npm install -D @michael4d45/effect-schema-generator
```

`npm install` ships native binaries under `binaries/` (Linux gnu/musl, macOS arm64/x64) for both `effect-schema` and `effect-schema-rust`. Override with `EFFECT_SCHEMA_BIN` (or `EFFECT_SCHEMA_RUST_BIN` for the Rust CLI).

## CLI

```bash
# PHP (Spatie Laravel Data)
effect-schema transform --config effect-schema.toml

# Rust DTOs
effect-schema-rust transform --config effect-schema.toml
```

## Vite

```ts
// PHP
import { laravelDataTypes } from '@michael4d45/effect-schema-generator/vite';

export default defineConfig({
  plugins: [laravelDataTypes()],
});
```

```ts
// Rust
import { rustDataTypes } from '@michael4d45/effect-schema-generator/vite';

export default defineConfig({
  plugins: [rustDataTypes()],
});
```

`laravelDataTypes` watches `data_paths` and `enum_paths` (`.php` files) from `effect-schema.toml` by default; `rustDataTypes` watches `sources` (`.rs` files). Pass `{ config: 'config/types.json' }` to use another TOML or JSON file, or `{ patterns: [...] }` for custom globs relative to the Vite root.

Override the binary with `EFFECT_SCHEMA_BIN`, `EFFECT_SCHEMA_RUST_BIN`, or `{ binary: '/path/to/binary' }`.

## PHP attributes

Keep `#[Optional]`, `#[Hidden]`, and `#[SnakeCase]` on Data classes. Those live in the Composer package `michael4d45/effect-schema-generator`. Generation itself should go through this npm package so Alpine CI and Vite never wait on Laravel boot.
