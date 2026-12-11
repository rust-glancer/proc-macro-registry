#[derive(size_of_no_padding::SizeOfNoPadding)]
pub struct Header {
    pub label: u8,
    pub flags: u32,
}

#[derive(size_of_no_padding::SizeOfNoPaddingAny)]
pub struct Prefix {
    pub kind: u8,
    pub flags: u16,
}
