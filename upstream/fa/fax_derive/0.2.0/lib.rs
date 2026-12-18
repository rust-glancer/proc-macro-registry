pub trait BitReader {}

pub struct Bits {
    pub data: u16,
    pub len: u8,
}

enum Entry<T> {
    Value(T, u8),
}

impl<T> Entry<T> {
    fn find(self, _reader: &mut impl BitReader) -> Option<T> {
        match self {
            Self::Value(value, _length) => Some(value),
        }
    }
}

#[derive(Clone, Copy)]
pub enum Mode {
    Pass,
}

fax_derive::bitmaps! {
    mode<Mode> { 0001 => Mode::Pass },
    white { 00 => 0 },
}

pub fn decode_mode(reader: &mut impl BitReader) -> Option<Mode> {
    mode::decode(reader)
}

pub fn encode_zero() -> Option<Bits> {
    white::encode(0)
}
