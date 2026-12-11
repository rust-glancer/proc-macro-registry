pub fn payload() -> Vec<u8> {
    deflate_macro::decompress!("fixtures/payload.txt")
}
