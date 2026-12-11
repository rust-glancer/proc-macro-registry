pub use mkit::{cbor, err_at, Error, Result};

use mkit::{
    cbor::{FromCbor, IntoCbor},
    Cborize, LocalCborize,
};

#[derive(Cborize)]
pub struct Frame {
    pub number: u32,
    pub payload: Vec<u8>,
}

impl Frame {
    const ID: u32 = 1;
}

#[derive(LocalCborize)]
pub struct Entry {
    pub name: String,
}

impl Entry {
    const ID: u32 = 2;
}

pub fn round_trip(frame: Frame, entry: Entry) -> Result<(Frame, Entry)> {
    Ok((
        Frame::from_cbor(frame.into_cbor()?)?,
        Entry::from_cbor(entry.into_cbor()?)?,
    ))
}
