//! Preserve the PHP generator's public writer API while sharing the renderer.
use crate::{ir::RootIr, plugins::Transformer, Config, Result};
pub use effect_schema_core::writer::{
    default_transform, enum_file_path, fqcn_file_path, relative_import_path, schema_file_path,
};

pub fn write(ir: &RootIr, transformers: &[Box<dyn Transformer>], config: &Config) -> Result<()> {
    let options = effect_schema_core::writer::WriteOptions {
        input_paths: config
            .data_paths
            .iter()
            .chain(&config.enum_paths)
            .cloned()
            .collect(),
        output_directory: config.output_directory.clone(),
        clear_output_directory_before_write: config.clear_output_directory_before_write,
    };
    effect_schema_core::writer::write(ir, transformers, &options).map_err(|err| {
        if err.kind() == std::io::ErrorKind::InvalidInput {
            crate::Error::Config(err.to_string())
        } else {
            err.into()
        }
    })
}
