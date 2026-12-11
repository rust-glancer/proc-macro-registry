use senax_encoder::{Decode, Decoder, Encode, Encoder, Pack, Packer, Unpack, Unpacker};

#[derive(Encode, Decode, Pack, Unpack)]
pub struct Entry {
    pub value: u16,
}

pub fn check(item: &Entry) -> senax_encoder::Result<(Entry, Entry)> {
    let mut tagged = bytes::BytesMut::new();
    let mut compact = bytes::BytesMut::new();
    item.encode(&mut tagged)?;
    item.pack(&mut compact)?;
    Ok((
        Entry::decode(&mut tagged.freeze())?,
        Entry::unpack(&mut compact.freeze())?,
    ))
}
