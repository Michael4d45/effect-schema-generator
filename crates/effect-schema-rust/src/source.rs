use anyhow::{ensure, Context, Result};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};
use syn::{punctuated::Punctuated, DeriveInput, Item, Token};
use walkdir::WalkDir;

pub struct Definition {
    pub path: PathBuf,
    pub input: DeriveInput,
}

pub type Index = BTreeMap<String, Vec<Definition>>;

pub fn discover(paths: impl Iterator<Item = PathBuf>) -> Result<Index> {
    let mut files = BTreeSet::new();
    for path in paths {
        for entry in WalkDir::new(path) {
            let entry = entry?;
            if entry.file_type().is_file()
                && entry.path().extension().is_some_and(|ext| ext == "rs")
            {
                files.insert(entry.path().canonicalize()?);
            }
        }
    }
    let mut index = Index::new();
    for file in files {
        let text = fs::read_to_string(&file).with_context(|| file.display().to_string())?;
        let parsed =
            syn::parse_file(&text).with_context(|| format!("parsing {}", file.display()))?;
        collect(parsed.items, &file, &mut index).with_context(|| file.display().to_string())?;
    }
    Ok(index)
}

fn collect(items: Vec<Item>, file: &Path, index: &mut Index) -> Result<()> {
    for item in items {
        let input: DeriveInput = match item {
            Item::Struct(s) => s.into(),
            Item::Enum(e) => e.into(),
            Item::Mod(m) => {
                if let Some((_, items)) = m.content {
                    collect(items, file, index)?;
                }
                continue;
            }
            _ => continue,
        };
        let mut exportable = is_input(&input);
        for attr in &input.attrs {
            if attr
                .path()
                .segments
                .last()
                .is_some_and(|s| s.ident == "model")
            {
                exportable = true;
            }
            if attr.path().is_ident("derive") {
                let derives =
                    attr.parse_args_with(Punctuated::<syn::Path, Token![,]>::parse_terminated)?;
                exportable |= derives
                    .iter()
                    .any(|p| p.segments.last().unwrap().ident == "Serialize");
            }
        }
        if exportable {
            index
                .entry(input.ident.to_string())
                .or_default()
                .push(Definition {
                    path: file.into(),
                    input,
                });
        }
    }
    Ok(())
}

pub fn lookup<'a>(index: &'a Index, name: &str) -> Result<&'a Definition> {
    let defs = index.get(name).with_context(|| {
        format!("unknown type {name}, expected a #[model], #[laravel::input] or Serialize declaration in sources")
    })?;
    ensure!(
        defs.len() == 1,
        "ambiguous {name} in {:?}",
        defs.iter().map(|d| &d.path).collect::<Vec<_>>()
    );
    Ok(&defs[0])
}

pub fn is_input(input: &DeriveInput) -> bool {
    input.attrs.iter().any(|attr| {
        let mut parts = attr.path().segments.iter();
        matches!((parts.next(), parts.next(), parts.next()), (Some(a), Some(b), None) if a.ident == "laravel" && b.ident == "input")
    })
}
