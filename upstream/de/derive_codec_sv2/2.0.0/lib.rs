use binary_sv2::{Error, GetSize, Seq0255, B0255};

#[derive(binary_sv2::Deserialize, binary_sv2::Serialize)]
pub struct Message<'decoder> {
    pub(crate) channel: u32,
    pub label: B0255<'decoder>,
    pub ids: Seq0255<'decoder, u32>,
}

#[derive(binary_sv2::Deserialize, binary_sv2::Serialize)]
#[already_sized]
pub struct Header {
    value: u32,
}

impl GetSize for Header {
    fn get_size(&self) -> usize {
        4
    }
}

pub fn owned_message(data: &mut [u8]) -> Result<MessageOwned, Error> {
    Ok(binary_sv2::from_bytes::<Message<'_>>(data)?.into_owned())
}

pub fn write_header(value: u32) -> Result<Vec<u8>, Error> {
    binary_sv2::to_bytes(Header { value })
}
