use packtool::{Packed, View};

#[derive(Packed)]
pub struct Record<T> {
    value: T,
    #[packed(accessor = false)]
    tag: u8,
}

#[derive(Packed)]
pub struct Code(#[packed(accessor = true)] u16);

pub fn access<'a>(view: View<'a, Record<u16>>) -> View<'a, u16> {
    Record::value(view)
}

pub fn sizes() -> (usize, usize) {
    (Record::<u16>::SIZE, Code::SIZE)
}

const MAGIC: u16 = 0x2211;

#[derive(Packed)]
#[packed(value(crate::MAGIC))]
pub struct Header;

pub fn header_size() -> usize {
    Header::SIZE
}
