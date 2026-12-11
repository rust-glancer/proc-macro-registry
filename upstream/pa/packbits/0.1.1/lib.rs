use packbits::pack;

#[pack(u16, msb)]
pub struct Header {
    #[bits(3)]
    pub version: u8,
    #[bits(5)]
    pub kind: u8,
    pub length: u8,
}

pub struct Kind(u8);

impl TryFrom<u8> for Kind {
    type Error = &'static str;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        Ok(Self(value))
    }
}

impl TryFrom<Kind> for u8 {
    type Error = &'static str;

    fn try_from(value: Kind) -> Result<Self, Self::Error> {
        Ok(value.0)
    }
}

#[pack(bytes = 3)]
pub struct Custom(#[bits(6)] pub Kind, #[skip(2)] pub u16);

pub fn header(header: Header) -> u16 {
    header.into()
}

pub fn decode(bytes: [u8; 3]) -> Result<Custom, &'static str> {
    Custom::try_from(bytes)
}
