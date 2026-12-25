mod lower;
mod source;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use effect_schema_core::{
    ir::{AttributeIr, TypeIr, WriterContext},
    plugins::{TransformInput, Transformer},
    writer::{self, WriteOptions},
};
use serde::Deserialize;
use std::{
    fs,
    io::{self, Write},
    path::PathBuf,
};

#[derive(Parser)]
#[command(
    version,
    about = "Generate Effect schemas from Laravel Rust response types"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    Transform {
        #[arg(long, default_value = "effect-schema.toml")]
        config: PathBuf,
        #[arg(long)]
        dry_run: bool,
        /// Override the configured output directory, relative to the working directory.
        #[arg(long)]
        output_directory: Option<PathBuf>,
    },
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Settings {
    sources: Vec<PathBuf>,
    roots: Vec<String>,
    output_directory: PathBuf,
}

// Postfix [] in the shared writer changes precedence for nullable or nested items.
struct Arrays;
impl Transformer for Arrays {
    fn can_transform(
        &self,
        input: TransformInput<'_>,
        context: WriterContext,
        _: &[AttributeIr],
        _: &[AttributeIr],
    ) -> bool {
        context != WriterContext::Schema
            && matches!(input, TransformInput::Type(TypeIr::Array { item: Some(_) }))
    }

    fn transform(
        &self,
        input: TransformInput<'_>,
        context: WriterContext,
        _: &[AttributeIr],
        _: &[AttributeIr],
        inner: &dyn Fn(&TypeIr, WriterContext) -> String,
    ) -> String {
        let TransformInput::Type(TypeIr::Array { item: Some(item) }) = input else {
            unreachable!()
        };
        format!("ReadonlyArray<{}>", inner(item, context))
    }
}

fn main() -> Result<()> {
    let Command::Transform {
        config,
        dry_run,
        output_directory,
    } = Cli::parse().command;
    let settings: Settings = toml::from_str(
        &fs::read_to_string(&config).with_context(|| format!("reading {}", config.display()))?,
    )
    .with_context(|| format!("parsing {}", config.display()))?;
    let base = config.parent().unwrap();
    let paths = settings.sources.iter().map(|p| base.join(p));
    let index = source::discover(paths)?;
    let ir = lower::generate(&index, settings.roots)?;
    let backend = WriteOptions {
        output_directory: output_directory.unwrap_or_else(|| base.join(settings.output_directory)),
        ..Default::default()
    };
    let message = if dry_run {
        serde_json::to_string_pretty(&ir)?
    } else {
        writer::write(&ir, &[Box::new(Arrays)], &backend)?;
        let count: usize = ir
            .namespaces
            .values()
            .map(|n| n.schemas.len() + n.enums.len())
            .sum();
        format!(
            "Generated {count} files in {}",
            backend.output_directory.display()
        )
    };
    if let Err(error) = writeln!(io::stdout().lock(), "{message}") {
        if error.kind() != io::ErrorKind::BrokenPipe {
            return Err(error.into());
        }
    }
    Ok(())
}
