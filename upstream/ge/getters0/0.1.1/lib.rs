use getters0::Getters;

#[derive(Getters)]
pub struct Packet<T: Copy> {
    #[get_mut]
    value: T,
    #[use_deref]
    bytes: Vec<u8>,
    #[getter_logic = "crate::inspect"]
    flags: u16,
    #[skip_getter]
    cache: u8,
}

fn inspect(flags: u16) -> u32 {
    flags.into()
}

#[derive(Getters)]
pub struct Tuple(u16, String);

pub fn check(mut packet: Packet<u16>, tuple: Tuple) -> u32 {
    *packet.value_mut() = *tuple.get_0();
    let _: &[u8] = packet.bytes();
    packet.flags()
}
