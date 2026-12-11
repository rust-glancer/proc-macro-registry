use superstruct::superstruct;

#[superstruct(variants(V1, V2), no_map_macros)]
pub struct Packet {
    #[superstruct(getter(copy, no_mut))]
    pub len: u32,
    pub name: String,
}

#[superstruct(variants(V1), variant_attributes(derive(Debug)), no_enum)]
pub struct Data {
    pub count: u32,
}

pub fn packet() -> Packet {
    let mut packet: Packet = PacketV1 {
        len: 1,
        name: String::new(),
    }
    .into();
    packet.name_mut().push('!');
    let _borrowed: PacketRef<'_> = packet.to_ref();
    packet
}

#[superstruct(variants(V1), no_map_macros)]
pub struct Envelope<T: Clone = u32> {
    pub data: T,
}

pub fn default_envelope(data: u32) -> Envelope {
    EnvelopeV1 { data }.into()
}
