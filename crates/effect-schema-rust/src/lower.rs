mod pagination;
use crate::source::{lookup, Index};
use anyhow::{bail, ensure, Context, Result};
use effect_schema_core::ir::{
    EnumCaseIr, EnumIr, NamespaceIr, PropertyIr, RootIr, SchemaIr, TypeIr as Ty,
};
use serde_derive_internals::{
    ast::{Container, Data, Field, Style},
    attr::TagType,
    Ctxt, Derive,
};
use std::collections::BTreeSet;
use syn::{Attribute, GenericArgument, PathArguments, Type};

const MODELS: &str = "App\\Models";
const ENUMS: &str = "App\\Enums";

struct Builder<'a> {
    index: &'a Index,
    pending: BTreeSet<String>,
    models: NamespaceIr,
    enums: NamespaceIr,
}

pub fn generate(index: &Index, roots: Vec<String>) -> Result<RootIr> {
    ensure!(!roots.is_empty(), "configure at least one response root");
    let mut builder = Builder {
        index,
        pending: BTreeSet::new(),
        models: NamespaceIr::new(MODELS),
        enums: NamespaceIr::new(ENUMS),
    };
    for root in roots {
        if root.starts_with("Paginator<") {
            let ty = syn::parse_str::<Type>(&root)?;
            builder.ty(&ty).with_context(|| format!("root {root}"))?;
        } else {
            builder.pending.insert(root);
        }
    }
    let mut visited = BTreeSet::new();
    while let Some(name) = builder.pending.pop_first() {
        if visited.insert(name.clone()) {
            let def = lookup(index, &name)?;
            builder
                .lower(&def.input)
                .with_context(|| format!("{} in {}", name, def.path.display()))?;
        }
    }
    let mut root = RootIr::default();
    for ns in [builder.models, builder.enums] {
        if !ns.schemas.is_empty() || !ns.enums.is_empty() {
            root.namespaces.insert(ns.namespace.clone(), ns);
        }
    }
    Ok(root)
}

fn unconditional(attrs: &[Attribute]) -> Result<()> {
    ensure!(
        !attrs
            .iter()
            .any(|a| a.path().is_ident("cfg") || a.path().is_ident("cfg_attr")),
        "conditional serialization requires a concrete DTO"
    );
    Ok(())
}

fn parts(ty: &Type) -> Result<(String, Vec<&Type>)> {
    let Type::Path(path) = ty else {
        bail!("expected a named Rust type")
    };
    ensure!(path.qself.is_none(), "unsupported associated type");
    let seg = path.path.segments.last().unwrap();
    let args = match &seg.arguments {
        PathArguments::None => vec![],
        PathArguments::AngleBracketed(a) => a
            .args
            .iter()
            .map(|arg| match arg {
                GenericArgument::Type(t) => Ok(t),
                _ => bail!("expected type argument"),
            })
            .collect::<Result<_>>()?,
        _ => bail!("unsupported function type"),
    };
    Ok((seg.ident.to_string(), args))
}

fn array(item: Ty) -> Ty {
    Ty::Array {
        item: Some(Box::new(item)),
    }
}
fn nullable(inner: Ty) -> Ty {
    Ty::Nullable {
        inner: Box::new(inner),
    }
}

impl Builder<'_> {
    fn lower(&mut self, input: &syn::DeriveInput) -> Result<()> {
        unconditional(&input.attrs)?;
        ensure!(
            input.generics.params.is_empty(),
            "generic declarations are unsupported"
        );
        let name = input.ident.to_string();
        ensure!(
            name.starts_with(|c: char| c.is_ascii_uppercase()) && name != "S",
            "expected an uppercase TypeScript type name other than S"
        );
        let cx = Ctxt::new();
        let request = crate::source::is_input(input);
        let direction = if request {
            Derive::Deserialize
        } else {
            Derive::Serialize
        };
        let container = Container::from_ast(&cx, input, direction, &input.ident);
        cx.check()?;
        let container = container.context("invalid Serde declaration")?;
        ensure!(
            !container.attrs.transparent()
                && container.attrs.type_into().is_none()
                && matches!(container.attrs.tag(), TagType::External),
            "unsupported Serde representation"
        );
        if request {
            ensure!(
                container.attrs.type_from().is_none()
                    && container.attrs.type_try_from().is_none()
                    && container.attrs.default().is_none(),
                "unsupported input conversion or struct default"
            );
        }
        match container.data {
            Data::Struct(Style::Struct, fields) => {
                let mut props = vec![];
                let mut keys = BTreeSet::new();
                for field in fields {
                    let names = field.attrs.name();
                    let key = if request {
                        names.deserialize_name()
                    } else {
                        names.serialize_name()
                    }
                    .to_string();
                    unconditional(&field.original.attrs)?;
                    if (request && field.attrs.skip_deserializing())
                        || (!request && field.attrs.skip_serializing())
                    {
                        continue;
                    }
                    ensure!(keys.insert(key.clone()), "duplicate serialized key {key}");
                    let prop = self
                        .property(&field, &key, request)
                        .with_context(|| format!("field {key}"))?;
                    props.push(prop);
                }
                self.models.schemas.push(SchemaIr::new(name, props));
            }
            Data::Enum(variants) => {
                let mut cases = vec![];
                for variant in variants {
                    unconditional(&variant.original.attrs)?;
                    if variant.attrs.skip_serializing() {
                        continue;
                    }
                    ensure!(
                        matches!(variant.style, Style::Unit)
                            && variant.attrs.serialize_with().is_none()
                            && !variant.attrs.untagged(),
                        "expected a unit variant at {}",
                        variant.ident
                    );
                    let value = variant.attrs.name().serialize_name().to_string();
                    // The backend interpolates values into both single and double quoted strings.
                    ensure!(
                        !value.contains(['\'', '"', '\\']) && !value.chars().any(char::is_control),
                        "unsupported enum literal {value:?}"
                    );
                    cases.push(EnumCaseIr::new(
                        variant.ident.to_string().trim_start_matches("r#"),
                        value,
                    ));
                }
                ensure!(!cases.is_empty(), "empty serialized enum");
                self.enums.enums.push(EnumIr::new(name, cases, "string"));
            }
            _ => bail!("expected named fields"),
        }
        Ok(())
    }

    fn property(&mut self, field: &Field<'_>, key: &str, request: bool) -> Result<PropertyIr> {
        ensure!(
            !field.attrs.flatten() && field.attrs.serialize_with().is_none(),
            "flatten and custom serialization require an explicit DTO"
        );
        let (name, args) = parts(field.ty)?;
        let mut optional = false;
        let ty = match (name.as_str(), args.as_slice()) {
            ("Password", []) if request => Ty::String,
            ("BelongsTo" | "HasOne", [item]) => {
                optional = true;
                self.ty(item)?
            }
            ("HasMany", [item]) => {
                optional = true;
                array(self.ty(item)?)
            }
            _ => self.ty(field.ty)?,
        };
        ensure!(key != "__proto__", "unsupported object key");
        let property = if key.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
            && key.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        {
            key.to_owned()
        } else {
            serde_json::to_string(key)?
        };
        let mut prop = PropertyIr::new(property, ty);
        if request {
            ensure!(
                field.attrs.deserialize_with().is_none(),
                "custom deserialization requires a DTO"
            );
            prop.optional = !field.attrs.default().is_none() || name == "Option";
            return Ok(prop);
        }
        prop.optional = optional;
        if let Some(predicate) = field.attrs.skip_serializing_if() {
            prop.optional = true;
            let mut segments = predicate.path.segments.iter().rev();
            if segments.next().is_some_and(|s| s.ident == "is_none")
                && segments.next().is_some_and(|s| s.ident == "Option")
            {
                ensure!(name == "Option", "Option::is_none on non-Option");
                prop.ty = self.ty(args[0])?;
            }
        }
        Ok(prop)
    }

    fn ty(&mut self, ty: &Type) -> Result<Ty> {
        let (name, args) = parts(ty)?;
        Ok(match (name.as_str(), args.as_slice()) {
            ("String" | "char" | "Ulid" | "Uuid" | "Timestamp" | "Decimal", []) => Ty::String,
            ("bool", []) => Ty::Bool,
            (
                "i8" | "i16" | "i32" | "i64" | "i128" | "isize" | "u8" | "u16" | "u32" | "u64"
                | "u128" | "usize",
                [],
            ) => Ty::Int,
            ("f32" | "f64", []) => Ty::Float,
            ("Paginator", [item]) => {
                let (model, params) = parts(item)?;
                ensure!(params.is_empty(), "expected a named page item");
                lookup(self.index, &model)?;
                let item = self.ty(item)?;
                let page = format!("{model}Paginator");
                for helper in [pagination::link(), pagination::page(&page, item)] {
                    ensure!(
                        !self.index.contains_key(&helper.name),
                        "pagination helper conflicts with {}",
                        helper.name
                    );
                    if !self.models.schemas.iter().any(|s| s.name == helper.name) {
                        self.models.schemas.push(helper);
                    }
                }
                Ty::class_ref(format!("{MODELS}\\{page}"))
            }
            ("Vec", [item]) => array(self.ty(item)?),
            ("Box", [item]) => self.ty(item)?,
            ("Option", [item]) => nullable(self.ty(item)?),
            ("HashMap" | "BTreeMap", [key, value]) => {
                let (key_name, params) = parts(key)?;
                ensure!(
                    key_name == "String" && params.is_empty(),
                    "only String map keys are supported"
                );
                Ty::Record {
                    key: Box::new(Ty::String),
                    value: Box::new(self.ty(value)?),
                }
            }
            (_, []) => {
                let def = lookup(self.index, &name)?;
                self.pending.insert(name.clone());
                if matches!(def.input.data, syn::Data::Enum(_)) {
                    Ty::enum_ref(format!("{ENUMS}\\{name}"))
                } else {
                    Ty::class_ref(format!("{MODELS}\\{name}"))
                }
            }
            _ => bail!("unsupported generic type {name}"),
        })
    }
}
