mod const_object_enum;
mod effect_schema_enum;
mod type_enum;
use crate::ir::{EnumIr, PropertyIr, SchemaIr, TypeIr, WriterContext};
pub use const_object_enum::ConstObjectEnumWriter;
pub use effect_schema_enum::EffectSchemaEnumWriter;
pub use type_enum::TypeEnumWriter;

pub trait Transformer: Send + Sync {
    fn can_transform(
        &self,
        input: TransformInput<'_>,
        context: WriterContext,
        class_attributes: &[crate::ir::AttributeIr],
        property_attributes: &[crate::ir::AttributeIr],
    ) -> bool;

    fn transform(
        &self,
        input: TransformInput<'_>,
        context: WriterContext,
        class_attributes: &[crate::ir::AttributeIr],
        property_attributes: &[crate::ir::AttributeIr],
        inner: &dyn Fn(&TypeIr, WriterContext) -> String,
    ) -> String;

    fn provides_file(&self) -> bool {
        false
    }

    fn file_path(&self) -> Option<String> {
        None
    }

    fn file_content(&self) -> Option<String> {
        None
    }

    /// Mutate IR before writing (optional/hidden/snake_case).
    fn preprocess(&self, _root: &mut crate::ir::RootIr) {}
}

#[derive(Clone, Copy)]
pub enum TransformInput<'a> {
    Type(&'a TypeIr),
    Schema(&'a SchemaIr),
    Enum(&'a EnumIr),
    Property(&'a PropertyIr),
}

pub(crate) fn is_enum_writer(t: &dyn Transformer) -> bool {
    let dummy = EnumIr::new("Dummy", Vec::new(), "string");
    t.can_transform(TransformInput::Enum(&dummy), WriterContext::Enum, &[], &[])
}
