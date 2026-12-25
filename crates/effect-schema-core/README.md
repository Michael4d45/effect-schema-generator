# effect-schema-core

Shared IR, transformer interface, enum writers and Effect TypeScript renderer for the PHP and Rust frontends. The only dependencies are Serde and serde_json. Source discovery, configuration, language-specific plugins and command-line parsing belong to each frontend.

Build a RootIr from named namespaces, then call writer::write with a slice of boxed Transformer values and WriteOptions. Use a dedicated output directory. Clearing defaults to false. The PHP wrapper forwards its existing configuration.

The current renderer follows the original namespace and import conventions. Both frontends use App-prefixed backslash-separated paths. Keep enum declarations separate from model namespaces when they need imports. Run `cargo test --workspace --locked` from the workspace root to test both frontends.
