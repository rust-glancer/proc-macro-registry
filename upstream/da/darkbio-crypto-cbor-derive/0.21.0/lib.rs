use darkbio_crypto::cbor::{Cbor, Decode, Encode, MapDecode, MapEncode};

#[derive(Cbor)]
#[cbor(array)]
pub struct Point {
    x: u64,
    y: u64,
}

#[derive(Cbor)]
pub struct Record {
    #[cbor(key = 2)]
    count: u64,
    #[cbor(key = -1)]
    name: Option<String>,
    #[cbor(key = 3)]
    nullable: Option<Option<u64>>,
}

pub fn point_traits<T: Encode + Decode>(_: &T) {}

pub fn map_traits<T: Encode + Decode + MapEncode + MapDecode>(_: &T) {}

pub fn check(point: &Point, record: &Record) {
    point_traits(point);
    map_traits(record);
}

#[derive(Cbor)]
pub struct Extension {
    #[cbor(key = 10)]
    label: String,
}

#[derive(Cbor)]
pub struct ExtendedRecord {
    #[cbor(key = 1)]
    count: u64,
    #[cbor(embed)]
    extension: Option<Extension>,
}
