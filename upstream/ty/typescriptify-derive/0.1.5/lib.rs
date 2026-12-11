extern crate typescriptify;
#[macro_use]
extern crate typescriptify_derive;

use typescriptify::TypeScriptifyTrait;

#[derive(TypeScriptify)]
pub struct Page {
    pub name: String,
    pub count: u64,
    pub hidden: Option<bool>,
    pub links: Vec<String>,
}

#[derive(TypeScriptify)]
pub enum Mode {
    Fast,
    Slow,
}

pub fn export_page() -> String {
    Page::type_script_ify()
}
