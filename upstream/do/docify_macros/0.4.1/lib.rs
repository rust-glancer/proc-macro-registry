#[docify::export]
pub fn increment(value: u8) -> u8 {
    value + 1
}

#[docify::export_content(example_body)]
pub mod demo {
    pub const LIMIT: u8 = 10;
}

#[doc = docify::embed!("lib.rs", increment)]
#[doc = docify::embed_run!(path: "lib.rs", item: example_body)]
pub struct Documented;

pub const TEMPLATE: &str = docify::compile_markdown!("input.md");
