//! An SSZ record omits its local cache, and a union prepends a variant selector.

#[derive(Debug, PartialEq, ssz_derive::Encode, ssz_derive::Decode)]
pub struct Record {
    pub id: u32,
    #[ssz(skip_serializing, skip_deserializing)]
    pub cache: Vec<u8>,
}

#[derive(Debug, PartialEq, ssz_derive::Encode, ssz_derive::Decode)]
#[ssz(enum_behaviour = "union")]
pub enum Value {
    Short(u16),
    Long(u32),
}

#[test]
fn wire_bytes_use_only_serialized_fields_and_the_union_selector() {
    use ssz::{Decode, Encode};

    let record = Record {
        id: 7,
        cache: vec![1, 2],
    };
    let encoded = record.as_ssz_bytes();
    assert_eq!(encoded, [7, 0, 0, 0]);
    assert_eq!(
        Record::from_ssz_bytes(&encoded).unwrap(),
        Record {
            id: 7,
            cache: Vec::new(),
        }
    );

    let encoded = Value::Long(7).as_ssz_bytes();
    assert_eq!(encoded, [1, 7, 0, 0, 0]);
    assert_eq!(Value::from_ssz_bytes(&encoded).unwrap(), Value::Long(7));
}
