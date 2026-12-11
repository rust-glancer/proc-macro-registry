use bincode::{BorrowDecode as ReadBorrowed, Decode as ReadOwned, Encode as WriteValue};

#[derive(Debug, PartialEq, WriteValue, ReadOwned)]
pub struct Record<T> {
    value: T,
}

#[derive(Debug, PartialEq, WriteValue, ReadBorrowed)]
#[bincode(decode_context = "()")]
pub struct Text<'a> {
    value: &'a str,
}

#[test]
fn owned_and_borrowed_codecs_round_trip() {
    let config = bincode::config::standard();
    let record = Record { value: 7u32 };
    let data = bincode::encode_to_vec(&record, config).unwrap();
    let (decoded, _): (Record<u32>, _) = bincode::decode_from_slice(&data, config).unwrap();
    assert_eq!(decoded, record);

    let text = Text { value: "sample" };
    let data = bincode::encode_to_vec(&text, config).unwrap();
    let (decoded, _): (Text<'_>, _) = bincode::borrow_decode_from_slice(&data, config).unwrap();
    assert_eq!(decoded, text);
}
