extern crate self as lang;

use lang_macros::scan_project;

pub struct LangCatalog;

impl LangCatalog {
    pub const fn new(_: &'static [CatalogEntry]) -> Self {
        Self
    }
}

pub struct CatalogEntry;

impl CatalogEntry {
    pub const fn new(_: u64, _: &'static str, _: [&'static str; 6]) -> Self {
        Self
    }
}

pub static CATALOG: LangCatalog = scan_project!("ui");
