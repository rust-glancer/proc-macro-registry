use std::{env, fs, path::PathBuf};

fn main() {
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo supplies OUT_DIR"));
    for package in ["status", "quilkin.filters.debug.v1alpha1"] {
        let path = out.join(format!("{package}.rs"));
        fs::write(path, "pub struct Status;").expect("write the witness module");
    }
}
