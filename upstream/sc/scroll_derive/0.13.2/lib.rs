use scroll::ctx::{FromCtx, IntoCtx, SizeWith, TryFromCtx, TryIntoCtx};

#[derive(scroll::Pread, scroll::Pwrite, scroll::SizeWith, scroll::IOread, scroll::IOwrite)]
pub struct Header {
    #[scroll(ctx = scroll::BE)]
    pub version: u16,
    pub data_len: u32,
}

#[derive(scroll::Pread, scroll::Pwrite)]
#[repr(u16)]
pub enum Code {
    Start = 1,
    Done = 2,
}

pub fn read_header(data: &[u8]) -> Result<(Header, usize), scroll::Error> {
    Header::try_from_ctx(data, scroll::LE)
}

pub fn write_header(header: &Header, dst: &mut [u8]) -> Result<usize, scroll::Error> {
    header.try_into_ctx(dst, scroll::LE)
}

pub fn fixed_size(data: &[u8], dst: &mut [u8]) -> usize {
    let header = Header::from_ctx(data, scroll::LE);
    (&header).into_ctx(dst, scroll::LE);
    header.into_ctx(dst, scroll::LE);
    Header::size_with(&scroll::LE)
}

pub fn read_code(data: &[u8]) -> Result<(Code, usize), scroll::Error> {
    Code::try_from_ctx(data, scroll::BE)
}

#[derive(scroll::SizeWith)]
pub struct GenericHeader<T>(pub T);

pub fn fixed_size_header() -> usize {
    use scroll::ctx::SizeWith;
    GenericHeader::<u32>::size_with(&scroll::LE)
}
