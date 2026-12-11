use std::{env, fs, path::PathBuf};

fn main() {
    let out_dir = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo sets the output directory"));
    fs::write(
        out_dir.join("Counter.rs"),
        "pub struct Counter; impl Counter { pub fn new() -> Self { Self } }",
    )
    .expect("the witness output directory is writable");
}
