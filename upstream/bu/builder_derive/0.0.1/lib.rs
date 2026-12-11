#[derive(builder_derive::Builder, builder_derive::Consumer)]
pub struct Packet {
    pub id: u32,
    pub body: String,
}
