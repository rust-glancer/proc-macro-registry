use deku::{
    deku_derive as Wire, DekuBitField as BitField, DekuRead as Read, DekuSize as Size,
    DekuWrite as Write,
};

#[derive(Debug, PartialEq, Read, Write, Size)]
pub struct Header {
    pub id: u16,
    pub class: u8,
}

#[derive(Debug, PartialEq, Read, Write, BitField)]
#[deku(id_type = "u8", bits = 2, endian = "big")]
pub enum Flag {
    #[deku(id = 0)]
    Off,
    #[deku(id = 3)]
    On,
}

#[Wire(DekuRead, DekuWrite)]
#[derive(Debug, PartialEq)]
pub struct Message {
    #[deku(temp, temp_value = "self.payload.len() as _")]
    len: u8,
    #[deku(count = "len")]
    pub payload: Vec<u8>,
}

#[test]
fn aliases_publish_the_generated_codec_traits() {
    use deku::{DekuContainerRead, DekuContainerWrite};

    let header = Header { id: 123, class: 4 };
    assert_eq!(Header::SIZE_BITS, 24);
    let bytes = header.to_bytes().unwrap();
    assert_eq!(Header::from_bytes((&bytes, 0)).unwrap().1, header);

    assert_eq!(Flag::BITS, 2);
    assert_eq!(Flag::from_bit_run(3).unwrap(), Flag::On);

    let message = Message {
        payload: vec![2, 4],
    };
    let bytes = message.to_bytes().unwrap();
    assert_eq!(bytes, [2, 2, 4]);
    assert_eq!(Message::from_bytes((&bytes, 0)).unwrap().1, message);
}

#[derive(deku::DekuSize)]
pub struct ByteWidth {
    #[deku(bytes = 2)]
    pub value: u32,
}

const _: () = assert!(<ByteWidth as deku::DekuSize>::SIZE_BITS == 16);
