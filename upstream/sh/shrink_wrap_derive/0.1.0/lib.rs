use shrink_wrap::prelude::{
    BufReader, BufWriter, DeserializeShrinkWrap, ElementSize, SerializeShrinkWrap, ShrinkWrap,
    ShrinkWrapError, derive_shrink_wrap, ww_repr,
};

#[derive(ShrinkWrap)]
pub struct Packet<'i> {
    pub value: &'i str,
    pub amount: u32,
}

#[derive_shrink_wrap]
pub struct Basic {
    enabled: bool,
    amount: u32,
}

#[derive(ShrinkWrap)]
#[ww_repr(u4)]
pub enum Kind {
    First,
    Other = 4,
}

pub fn serialize(packet: &Packet<'_>, bytes: &mut [u8]) -> Result<u8, ShrinkWrapError> {
    let wire = packet.to_ww_bytes(bytes)?;
    let _ = Packet::from_ww_bytes(wire)?;
    Ok(Kind::Other.discriminant())
}

pub fn serialize_kind(kind: &Kind, bytes: &mut [u8]) -> Result<u8, ShrinkWrapError> {
    let wire = kind.to_ww_bytes(bytes)?;
    Ok(Kind::from_ww_bytes(wire)?.discriminant())
}
