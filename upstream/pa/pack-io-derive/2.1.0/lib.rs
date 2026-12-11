use pack_io::{Deserialize, DeserializeView, Serialize};

#[derive(Serialize, Deserialize)]
#[pack_io(version = 2)]
pub struct Message {
    pub id: u32,
    #[pack_io(since = 2)]
    pub label: String,
    #[pack_io(skip)]
    pub in_memory: bool,
}

#[derive(Serialize, DeserializeView)]
pub struct Borrowed<'a> {
    pub label: &'a str,
    pub bytes: &'a [u8],
}

pub fn encode(message: &Message) -> pack_io::Result<Vec<u8>> {
    pack_io::encode(message)
}

pub fn decode(bytes: &[u8]) -> pack_io::Result<Message> {
    pack_io::decode(bytes)
}

pub fn view(bytes: &[u8]) -> pack_io::Result<Borrowed<'_>> {
    pack_io::decode_view(bytes)
}
