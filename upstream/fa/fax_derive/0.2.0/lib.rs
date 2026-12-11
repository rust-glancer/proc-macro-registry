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

fax_derive::bitmaps! {
    white { 00 => 0 }
}

pub fn encode_zero() -> Option<Bits> {
    white::encode(0)
}
