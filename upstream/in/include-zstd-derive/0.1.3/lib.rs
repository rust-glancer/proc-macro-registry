pub fn assets() -> (&'static str, &'static [u8], include_zstd::ZstdAsset) {
    (
        include_zstd::file_str!("lib.rs", "hello.txt"),
        include_zstd::file_bytes!("hello.txt"),
        include_zstd::include_zstd!("hello.txt"),
    )
}

pub fn literals() -> (&'static str, &'static [u8]) {
    (include_zstd::str!("hello"), include_zstd::bytes!(b"hello"))
}
