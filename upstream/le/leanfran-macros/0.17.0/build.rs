use std::{env, fs, path::PathBuf};

fn main() {
    println!("cargo:rerun-if-changed=lib.rs");
    let root = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo sets OUT_DIR"));
    let hash = leanfran_build::syntax::file_hash("lib.rs");
    let output = root.join("leanfran").join(hash);
    fs::create_dir_all(&output).expect("create the fixture output directory");
    fs::write(output.join("prices.rs"), "pub fn total() -> u32 { 1 }\n")
        .expect("write the fixture Rust module");
}
