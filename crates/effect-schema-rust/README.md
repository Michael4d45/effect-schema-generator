# Rust DTOs to Effect Schema

The `effect-schema-rust` CLI reads Rust source with syn and Serde’s derive internals, then uses [effect-schema-core](../effect-schema-core) to write Effect 3 schemas and TypeScript interfaces. It does not compile or boot the target app.

## Run the example

From the workspace root, run

```sh
cargo build --locked -p effect-schema-rust
target/debug/effect-schema-rust transform --config crates/effect-schema-rust/effect-schema.toml
```

This writes six files under `crates/effect-schema-rust/target/generated/App`. The example starts from [Report](fixtures/models.rs), follows its paginated projects to tasks and a status enum, and ignores unrelated types. Pass `--dry-run` to print the intermediate representation as JSON without writing files.

## Configure an application

Run `effect-schema-rust transform --config /path/to/effect-schema.toml` with a config like this one.

```toml
sources = ["src/models.rs", "src/responses"]
roots = ["Exam", "Paginator<Exam>"]
output_directory = "resources/js/schemas"
```

Paths resolve relative to the TOML file. Sources can be individual Rust files or directories scanned recursively. Specify at least one root by its unique short name. Only reachable types are written. Matching output files are overwritten. Unrelated and stale files are preserved. To check for changes, pass `--output-directory` with a fresh directory and compare the entire output tree with the committed schemas. Relative overrides resolve from the working directory.

With this example, import `ExamSchema` from `./schemas/App/Models/Exam` and run `Schema.decodeUnknownSync(ExamSchema)(payload)` with `Schema` from `effect`. Enums live under `App/Enums`. A paginated root emits `ExamPaginatorSchema` plus a shared pagination link schema.

## Supported response contracts

- Named `#[model]` structs and named structs or unit enums deriving `Serialize`, including qualified macro paths. Serde serialization names, case conversion, skips and conditional omission are honored. A normal Option field is required and nullable. Skipping with Option::is_none makes it optional and non-null when present.
- Explicit `#[laravel::input]` roots use Serde deserialization names, skips and defaults. Plain Password fields become strings. Input Option fields accept omission or null. The reader targets flat form structs. Server-side validation rules still apply.
- Strings, chars, booleans, numeric primitives, Box, Option, Vec, String-keyed HashMap/BTreeMap and references to discovered types. Timestamp, Decimal, Uuid and Ulid use strings. Numeric schemas use S.Number and cannot guarantee safe integer precision.
- Laravel Rust 0.1.1 BelongsTo, HasOne and HasMany are optional when unloaded. A nullable target accepts null when loaded. Recursive model values use the shared writer's suspended references. Paginator supports a named item type as a field or root.

This first version matches the final path segment, assumes standard type spellings and does not resolve aliases, evaluate Cargo features, expand macros or verify framework versions. Keep sources narrow and names unique, including built-in type names. Use explicit DTOs for custom serialization, relation aggregates, pivots and dynamic responses. Unresolved references, ambiguous declarations, conditional fields, flatten, payload enums and generic declarations produce errors. Request validation and simple/cursor pagination are outside this version.

## Verify

Run `cargo test --locked -p effect-schema-rust`. For an optional decoder smoke test, run these commands from the workspace root.

```sh
cd crates/effect-schema-rust
npm install --no-save --package-lock=false effect@3.22.6 typescript@5
cargo run --locked -- transform
node_modules/.bin/tsc --strict --skipLibCheck --target es2022 --module commonjs target/generated/App/Models/Report.ts
node tests/decode.cjs
```
