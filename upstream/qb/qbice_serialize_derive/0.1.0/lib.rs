//! A skipped cache field is reconstructed from its default on decode.

#[derive(Debug, PartialEq, qbice_serialize::Encode, qbice_serialize::Decode)]
#[serialize_crate(qbice_serialize)]
pub struct Record<T> {
    pub payload: T,
    #[serialize(skip)]
    pub cache: Vec<u8>,
}

#[test]
fn round_trip_ignores_the_cache() {
    use qbice_serialize::{Plugin, postcard};

    let plugin = Plugin::new();
    let value = Record {
        payload: 17u32,
        cache: vec![1, 2],
    };
    let bytes = postcard::encode(&value, &plugin).unwrap();
    let value: Record<u32> = postcard::decode(&bytes[..], &plugin).unwrap();
    assert_eq!(
        value,
        Record {
            payload: 17,
            cache: Vec::new(),
        }
    );
}
