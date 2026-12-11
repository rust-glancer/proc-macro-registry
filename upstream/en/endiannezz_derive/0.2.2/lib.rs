#[derive(endiannezz::Io)]
#[endian(le)]
pub struct Header {
    pub length: u32,
    #[endian(be)]
    pub flags: u16,
}

#[repr(u16)]
#[derive(Clone, Copy, endiannezz::Io)]
#[endian(be)]
pub enum Marker {
    Empty = 0,
    Present = 16,
}
