use xdr_extras::{DeserializeWithDiscriminant, SerializeWithDiscriminant};

#[derive(DeserializeWithDiscriminant, SerializeWithDiscriminant)]
#[repr(u32)]
pub enum Packet {
    Empty = 0,
    Number(u32) = 2,
    Named {
        count: u32,
    } = 3,
    #[serde(other)]
    Other = 9,
}
