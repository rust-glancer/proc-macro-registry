use desert_rust::BinaryCodec;

#[derive(BinaryCodec)]
pub struct Record {
    pub count: u32,
    #[transient(false)]
    pub cached: bool,
}

#[derive(BinaryCodec)]
#[desert(transparent)]
pub struct Id(pub u32);

#[derive(BinaryCodec)]
#[desert(sorted_constructors)]
pub enum Packet {
    Number(u32),
    Empty,
}
