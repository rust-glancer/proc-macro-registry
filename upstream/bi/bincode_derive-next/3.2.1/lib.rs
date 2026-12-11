use bincode_next::{
    BitPacked as PackBits, BorrowDecode as ReadBorrowed, Decode as ReadWire, Encode as WriteWire,
    Fingerprint as Schema, StaticSize as MaxSize, ZeroCopy as NativeLayout,
};

#[derive(Debug, PartialEq, WriteWire, ReadWire, Schema, MaxSize)]
pub struct Header {
    pub kind: u8,
    pub number: u32,
}

#[derive(Debug, PartialEq, WriteWire, ReadBorrowed)]
pub struct Borrowed<'a> {
    pub label: &'a str,
}

#[derive(Debug, PartialEq, PackBits)]
pub struct Flags {
    #[bincode(bits = 3)]
    pub kind: u8,
}

#[derive(NativeLayout)]
#[repr(C)]
pub struct Layout {
    pub id: u8,
}

#[test]
fn facade_aliases_expose_the_generated_traits() {
    use bincode_next::config::standard;

    let header = Header {
        kind: 1,
        number: 17,
    };
    let config = standard().with_fingerprint();
    let bytes = bincode_next::encode_to_vec(&header, config).unwrap();
    let (decoded, _) = bincode_next::decode_from_slice::<Header, _>(&bytes, config).unwrap();
    assert_eq!(decoded, header);
    assert_eq!(Header::MAX_SIZE, 6);

    let bytes = bincode_next::encode_to_vec(Borrowed { label: "wire" }, standard()).unwrap();
    let (restored, _) =
        bincode_next::borrow_decode_from_slice::<Borrowed<'_>, _>(&bytes, standard()).unwrap();
    assert_eq!(restored.label, "wire");

    let config = standard().with_bit_packing();
    let bytes = bincode_next::encode_to_vec(Flags { kind: 3 }, config).unwrap();
    let (flags, _) = bincode_next::decode_from_slice::<Flags, _>(&bytes, config).unwrap();
    assert_eq!(flags.kind, 3);

    let _ = LayoutBuilder { id: 4 };
    assert_eq!(<Layout as bincode_next::relative_ptr::StaticSize>::SIZE, 1);
}
