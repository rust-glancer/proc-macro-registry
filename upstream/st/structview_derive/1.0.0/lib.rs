use structview::View;

#[repr(C)]
#[derive(Clone, Copy, View)]
pub struct Header {
    pub size: u8,
    pub kind: u8,
}

#[repr(C)]
#[derive(Clone, Copy, View)]
pub union Key {
    pub pair: [u8; 2],
    pub first: u8,
}

pub fn header(bytes: &[u8]) -> Result<&Header, structview::Error> {
    Header::view(bytes)
}

pub fn key(bytes: &[u8]) -> Result<&Key, structview::Error> {
    Key::view(bytes)
}
