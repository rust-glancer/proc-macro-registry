use docify_macros_clone as docify;

#[docify::export(sample)]
pub fn increment(value: u32) -> u32 {
    value + 1
}

#[docify::export_content(body)]
mod example {
    pub const VALUE: u32 = 42;
}

pub const EMBEDDED: &str = docify::embed!("lib.rs", sample);
pub const RUNNABLE: &str = docify::embed_run!("lib.rs", body);
pub const GUIDE: &str = docify::compile_markdown!("example.md");

pub fn example_value() -> u32 {
    example::VALUE
}
