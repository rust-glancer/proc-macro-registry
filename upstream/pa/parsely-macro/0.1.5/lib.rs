use parsely_rs::{
    BitBuf, BitBufMut, ByteOrder, ParselyRead, ParselyResult, ParselyWrite, StateSync,
};

#[derive(ParselyRead, ParselyWrite)]
pub struct Packet {
    pub code: u8,
}

pub fn check<T, R, W>(reader: &mut R, writer: &mut W) -> ParselyResult<Packet>
where
    T: ByteOrder,
    R: BitBuf,
    W: BitBufMut,
{
    let mut packet = Packet::read::<T>(reader, ())?;
    packet.sync(())?;
    packet.write::<T>(writer, ())?;
    Ok(packet)
}
