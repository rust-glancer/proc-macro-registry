use serde_smb::{DeserializeSmbEnum, DeserializeSmbStruct, SerializeSmbEnum, SerializeSmbStruct};

#[derive(SerializeSmbStruct, DeserializeSmbStruct)]
pub struct Header {
    pub code: u16,
    pub flags: u8,
}

#[derive(SerializeSmbEnum, DeserializeSmbEnum)]
pub enum Item {
    #[smb(tag = "Current", size = "2")]
    Current(u16),
    #[smb(tag = "Empty", size = "0")]
    Empty,
}

pub fn header(bytes: &[u8]) -> Result<Header, serde_smb::Error> {
    serde_smb::from_slice(bytes)
}
