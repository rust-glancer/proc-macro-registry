use storekey::{BorrowDecode, Decode, Encode, ToEscaped};

#[derive(Debug, PartialEq, Encode, Decode, BorrowDecode)]
#[storekey(format = "()")]
pub struct Header {
    pub version: u8,
    pub value: u16,
}

#[derive(Encode, ToEscaped)]
struct Key<'data> {
    label: &'data str,
    bytes: &'data [u8],
}

pub fn exercise() {
    let header = Header {
        version: 1,
        value: 3,
    };
    let bytes = storekey::encode_vec(&header).expect("encodable header");
    assert_eq!(
        storekey::decode::<_, Header>(bytes.as_slice()).expect("owned header"),
        header,
    );
    assert_eq!(
        storekey::decode_borrow::<Header>(&bytes).expect("borrowed header"),
        header,
    );

    let before = Key {
        label: "ready\0",
        bytes: &[0, 1],
    };
    let bytes = storekey::encode_vec(&before).expect("encodable key");
    let escaped: <Key<'_> as ToEscaped>::Escaped<'_> =
        storekey::decode_borrow(bytes.as_slice()).expect("escaped key");
    assert_eq!(before.label, escaped.label);
    assert_eq!(before.bytes, escaped.bytes);
    assert_eq!(
        storekey::encode_vec(&escaped).expect("encodable view"),
        bytes
    );
}
