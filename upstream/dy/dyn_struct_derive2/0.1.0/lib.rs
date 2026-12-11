use dyn_struct_derive2::DynStruct;

#[repr(C)]
#[derive(DynStruct)]
pub struct Packet {
    pub prefix: u32,
    pub payload: [u8],
}

pub fn build(prefix: u32, tail: dyn_struct2::DynArg<[u8]>) -> Box<Packet> {
    Packet::new(prefix, tail)
}
