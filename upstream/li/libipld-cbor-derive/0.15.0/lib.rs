use libipld::cbor::DagCborCodec;
use libipld::codec::{Decode, Encode};
use libipld::DagCbor;

#[derive(DagCbor)]
#[ipld(repr = "value")]
pub struct Id(pub u64);

#[derive(DagCbor)]
pub struct Entry {
    #[ipld(rename = "display")]
    pub label: String,
    #[ipld(default = false)]
    pub stale: bool,
}

pub fn record(entry: &Entry) -> libipld::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    entry.encode(DagCborCodec, &mut bytes)?;
    Ok(bytes)
}

pub fn read(bytes: &[u8]) -> libipld::Result<Entry> {
    Entry::decode(DagCborCodec, &mut std::io::Cursor::new(bytes))
}
