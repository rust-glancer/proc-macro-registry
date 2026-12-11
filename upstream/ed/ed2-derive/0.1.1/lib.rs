#[derive(ed2::Encode, ed2::Decode)]
pub struct Data {
    pub count: u32,
    pub value: u16,
}
