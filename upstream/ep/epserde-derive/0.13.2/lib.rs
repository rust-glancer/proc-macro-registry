use epserde::{Epserde as DeriveCodec, TypeInfo as DeriveLayout};

#[derive(Debug, PartialEq, DeriveCodec)]
#[epserde(deep_copy)]
pub struct Payload {
    pub values: Vec<u32>,
}

#[derive(Debug, PartialEq, Clone, Copy, DeriveCodec)]
#[repr(C)]
#[epserde(zero_copy)]
pub struct Header {
    pub kind: u32,
    pub length: u32,
}

#[derive(DeriveLayout)]
pub struct HeaderMetadata {
    pub kind: u32,
}

#[test]
fn facade_aliases_expose_codec_and_layout_traits() {
    use epserde::{Deserialize, Serialize, TypeHash};
    use std::hash::DefaultHasher;
    use std::io::Cursor;

    let packet = Payload {
        values: vec![1, 2, 3],
    };
    let mut bytes = Cursor::new(Vec::new());
    // The input to deserialization is the exact byte sequence just written for Payload.
    unsafe { packet.serialize(&mut bytes) }.unwrap();
    let restored =
        unsafe { Payload::deserialize_full(&mut Cursor::new(bytes.into_inner())) }.unwrap();
    assert_eq!(restored, packet);

    fn check_zero<T: epserde::traits::copy_type::ZeroCopy>() {}
    check_zero::<Header>();
    HeaderMetadata::type_hash(&mut DefaultHasher::new());
}
