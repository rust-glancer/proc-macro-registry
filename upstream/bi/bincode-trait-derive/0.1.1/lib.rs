use bincode_trait_derive::{BorrowDecodeFromDecode, Decode, Encode};

pub trait Lookup {}

pub struct Registry;

impl Lookup for Registry {}

#[derive(Debug, PartialEq, Encode, Decode, BorrowDecodeFromDecode)]
#[trait_decode(trait = Lookup)]
pub struct Entry<T> {
    pub data: T,
}

#[derive(Debug, PartialEq, Encode, Decode, BorrowDecodeFromDecode)]
#[trait_decode(context_type = Registry)]
pub struct Snapshot(pub u64);

pub fn exercise() {
    let config = bincode::config::standard();
    let entry = Entry { data: 42_u16 };
    let bytes = bincode::encode_to_vec(&entry, config).expect("encodable entry");
    let (decoded, _) =
        bincode::decode_from_slice_with_context::<_, Entry<u16>, _>(&bytes, config, Registry)
            .expect("decode with trait context");
    assert_eq!(decoded, entry);

    let snapshot = Snapshot(7);
    let bytes = bincode::encode_to_vec(&snapshot, config).expect("encodable snapshot");
    let (decoded, _) =
        bincode::borrow_decode_from_slice_with_context::<_, Snapshot, _>(&bytes, config, Registry)
            .expect("decode with concrete context");
    assert_eq!(decoded, snapshot);
}
