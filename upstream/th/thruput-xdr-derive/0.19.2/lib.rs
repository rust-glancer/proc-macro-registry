//! The same type supports runtime decoding, constant encoding, and XDR descriptions.

#[derive(
    Debug,
    PartialEq,
    xdrs::ReadXDR,
    xdrs::WriteXDR,
    xdrs::XDR,
    xdrs::ConstWriteXDR,
    xdrs::ConstXDRSize,
)]
#[xdr(name = "PacketHeader")]
pub struct Header {
    pub kind: u32,
    pub flags: u32,
}

#[test]
fn runtime_and_constant_writers_agree() {
    use xdrs::xdr_repr::HasTypeDef;

    const HEADER: Header = Header { kind: 3, flags: 4 };
    const ENCODED: [u8; HEADER.const_cxs_size()] = {
        let mut writer = xdrs::cxs::ConstWriter::<{ HEADER.const_cxs_size() }>::new();
        HEADER.const_write_cxs(&mut writer);
        writer.into_bytes()
    };

    assert_eq!(xdrs::cxs::encode(&HEADER).unwrap(), ENCODED);
    assert_eq!(xdrs::cxs::decode::<Header>(&ENCODED).unwrap(), HEADER);
    assert!(<Header as xdrs::cxs::ConstMaxSize>::MAX_SIZE.unwrap() >= ENCODED.len());
    assert_eq!(Header::type_ident(), xdrs::xdr_repr::ident("PacketHeader"));
}
