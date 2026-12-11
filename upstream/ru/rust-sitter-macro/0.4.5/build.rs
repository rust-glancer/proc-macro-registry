use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=lib.rs");
    rust_sitter_tool::build_parsers(&PathBuf::from("lib.rs"));
}
