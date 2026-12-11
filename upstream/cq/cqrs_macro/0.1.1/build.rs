fn main() {
    let out_dir = std::env::var_os("OUT_DIR").expect("Cargo provides OUT_DIR");
    std::fs::write(
        std::path::Path::new(&out_dir).join("appid"),
        "registry.witness",
    )
    .expect("write the witness application ID");
}
