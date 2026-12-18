use lurk_ipld::DagCbor;
use lurk_ipld::cbor::DagCborCodec;
use lurk_ipld::codec::Codec;

#[derive(DagCbor)]
pub struct Record {
    #[ipld(rename = "id")]
    pub identifier: u32,
}

pub fn encode(record: &Record) -> lurk_ipld::Result<Vec<u8>> {
    DagCborCodec.encode(record)
}
