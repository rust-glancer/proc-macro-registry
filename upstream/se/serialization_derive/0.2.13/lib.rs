#[derive(serialization::Serializable)]
pub struct Record {
    pub id: u32,
}

#[derive(serialization::Encode)]
pub struct Outbound {
    pub label: String,
}

#[derive(serialization::Decode)]
pub struct Inbound {
    pub label: String,
}

#[derive(serialization::Serializable)]
pub enum Message {
    Empty,
    Number(u32),
    Text { label: String },
}

pub fn message_traits() {
    fn needs_codec<T: serialization::Encode + serialization::Decode>() {}

    needs_codec::<Message>();
}
