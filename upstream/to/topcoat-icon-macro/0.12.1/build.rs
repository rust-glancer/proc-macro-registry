use std::{env, fs, path::PathBuf};

fn main() {
    // Stage a local set so the witness needs no Iconify service or download.
    let dir = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo sets OUT_DIR"))
        .join("topcoat-icon-iconify");
    fs::create_dir_all(&dir).expect("create the Iconify stage directory");
    fs::write(
        dir.join("demo.json"),
        r#"{"prefix":"demo","icons":{"dot":{"body":"<circle cx='4' cy='4' r='1'/>"}},"width":8,"height":8}"#,
    )
    .expect("stage the local Iconify set");
}
