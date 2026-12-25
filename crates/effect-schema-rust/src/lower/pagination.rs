//! Mirrors laravel-rust-database 0.1.1's Paginator and Link serializers.
use super::{array, nullable, PropertyIr, SchemaIr, Ty, MODELS};

pub(super) fn link() -> SchemaIr {
    let mut page = PropertyIr::new("page", nullable(Ty::Int));
    page.optional = true; // Gap links omit this key.
    SchemaIr::new(
        "PaginationLink",
        vec![
            PropertyIr::new("url", nullable(Ty::String)),
            PropertyIr::new("label", Ty::String),
            page,
            PropertyIr::new("active", Ty::Bool),
        ],
    )
}

pub(super) fn page(name: &str, item: Ty) -> SchemaIr {
    let link = Ty::class_ref(format!("{MODELS}\\PaginationLink"));
    SchemaIr::new(
        name,
        vec![
            PropertyIr::new("current_page", Ty::Int),
            PropertyIr::new("data", array(item)),
            PropertyIr::new("first_page_url", Ty::String),
            PropertyIr::new("from", nullable(Ty::Int)),
            PropertyIr::new("last_page", Ty::Int),
            PropertyIr::new("last_page_url", Ty::String),
            PropertyIr::new("links", array(link)),
            PropertyIr::new("next_page_url", nullable(Ty::String)),
            PropertyIr::new("path", Ty::String),
            PropertyIr::new("per_page", Ty::Int),
            PropertyIr::new("prev_page_url", nullable(Ty::String)),
            PropertyIr::new("to", nullable(Ty::Int)),
            PropertyIr::new("total", Ty::Int),
        ],
    )
}
