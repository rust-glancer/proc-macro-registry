use scroll::ctx::{FromCtx, IntoCtx, SizeWith, TryFromCtx, TryIntoCtx};

#[derive(
    Debug,
    PartialEq,
    scroll::Pread,
    scroll::Pwrite,
    scroll::SizeWith,
    scroll::IOread,
    scroll::IOwrite,
)]
pub struct Trailer {
    pub magic: [u8; 4],
    pub version: u16,
    pub length: u32,
}

pub fn read_trailer(bytes: &[u8]) -> Result<(Trailer, usize), scroll::Error> {
    Trailer::try_from_ctx(bytes, scroll::BE)
}

pub fn write_trailer(trailer: &Trailer, dst: &mut [u8]) -> Result<usize, scroll::Error> {
    trailer.try_into_ctx(dst, scroll::BE)
}

pub fn fixed_copy(src: &[u8], dst: &mut [u8]) -> usize {
    let trailer = Trailer::from_ctx(src, scroll::BE);
    (&trailer).into_ctx(dst, scroll::BE);
    Trailer::size_with(&scroll::BE)
}

#[derive(
    Clone, Copy, scroll::Pread, scroll::Pwrite, scroll::SizeWith, scroll::IOread, scroll::IOwrite,
)]
pub struct Word<T>(pub T);

pub fn read_word(bytes: &[u8]) -> Result<(Word<u16>, usize), scroll::Error> {
    Word::<u16>::try_from_ctx(bytes, scroll::LE)
}

#[test]
fn round_trip() {
    let trailer = Trailer {
        magic: *b"test",
        version: 1,
        length: 42,
    };
    let mut bytes = [0; 10];
    assert_eq!(write_trailer(&trailer, &mut bytes).unwrap(), 10);
    let mut copy = [0; 10];
    assert_eq!(fixed_copy(&bytes, &mut copy), 10);
    assert_eq!(read_trailer(&copy).unwrap(), (trailer, 10));
    Word(55u16).into_ctx(&mut bytes, scroll::LE);
    let (Word(value), len) = read_word(&bytes).unwrap();
    assert_eq!((value, len), (55, 2));
}
