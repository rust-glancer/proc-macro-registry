#[derive(serde_more::SerializeMore)]
#[more(key = "size", value = "length")]
pub struct Packet {
    #[serde(rename = "bytes")]
    pub data: Vec<u8>,
}

impl Packet {
    fn length(&self) -> usize {
        self.data.len()
    }
}
