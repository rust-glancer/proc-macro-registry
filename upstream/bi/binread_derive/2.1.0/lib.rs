use binread::{derive_binread, BinRead};

#[derive(BinRead)]
#[br(little, import(prefix: u16))]
pub struct Header {
    pub len: u16,
    #[br(calc(prefix))]
    pub prefix: u16,
}

#[derive_binread]
#[derive(Debug)]
pub struct Packet {
    #[br(temp)]
    size: u8,
    #[br(count = size)]
    pub bytes: Vec<u8>,
}

pub fn header(prefix: u16, buf: &[u8]) -> binread::BinResult<Header> {
    Header::read_args(&mut binread::io::Cursor::new(buf), (prefix,))
}

#[derive(BinRead)]
#[br(import_tuple = args: (u16, u8))]
pub struct Tagged {
    #[br(calc(args.0))]
    pub prefix: u16,
    #[br(parse_with = read_tag, args(args.1))]
    pub tag: u8,
}

fn read_tag<R: binread::io::Read + binread::io::Seek>(
    _reader: &mut R,
    _options: &binread::ReadOptions,
    (tag,): (u8,),
) -> binread::BinResult<u8> {
    Ok(tag)
}
