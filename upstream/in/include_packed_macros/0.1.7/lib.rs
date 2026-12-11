use include_packed::include_packed;

pub fn asset() -> Vec<u8> {
    include_packed!("assets/example.txt")
}
