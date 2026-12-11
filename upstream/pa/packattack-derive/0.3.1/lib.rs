use packattack::*;
use packattack_derive::FromBitReader;

pub struct DecodeError;
pub type ERROR = DecodeError;

pub struct Header;

#[async_trait]
impl<R> FromBitReader<ERROR, R> for Header
where
    R: Read + Send + Unpin,
{
    async fn from_bitreader(_: &mut bitreader_async::BitReader<R>) -> Result<Self, ERROR> {
        Ok(Header)
    }
}

#[derive(FromBitReader)]
pub struct Packet {
    pub heading: Header,
}

#[derive(FromBitReader)]
pub struct Short(pub Header, pub Header);
