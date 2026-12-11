fn main() {
    include_packed::Config::new("assets")
        .build()
        .expect("pack the witness asset");
}
