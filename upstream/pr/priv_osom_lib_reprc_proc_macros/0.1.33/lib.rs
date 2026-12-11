#[osom_lib_reprc::macros::reprc]
pub struct Payload(pub u32);

#[osom_lib_reprc::macros::reprc]
pub struct Packet {
    pub id: u32,
    pub payload: Payload,
}
