use zeroable::Zeroable;

#[derive(Zeroable)]
pub struct Header<T>(pub T, pub u16);

#[derive(Zeroable)]
#[repr(u8)]
pub enum State {
    Active = 1,
    Empty = 0,
}

pub fn empty_header() -> Header<u32> {
    Header::zeroed()
}
