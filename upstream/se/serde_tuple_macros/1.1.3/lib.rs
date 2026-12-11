use serde_tuple::{Deserialize_tuple as ReadTuple, Serialize_tuple as WriteTuple};

#[derive(Debug, PartialEq, ReadTuple, WriteTuple)]
pub struct Packet<'a> {
    pub id: u8,
    pub label: &'a str,
}

#[test]
fn named_fields_are_written_and_read_as_tuple_elements() {
    let packet = Packet {
        id: 7,
        label: "sample",
    };
    let encoded = serde_json::to_string(&packet).unwrap();
    assert_eq!(encoded, r#"[7,"sample"]"#);

    let decoded: Packet<'_> = serde_json::from_str(&encoded).unwrap();
    assert_eq!(decoded, packet);
}
