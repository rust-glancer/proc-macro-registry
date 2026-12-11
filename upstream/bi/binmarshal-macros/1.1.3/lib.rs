use std::ops::{Deref, DerefMut};

use binmarshal::{Demarshal, Marshal, MarshalUpdate, Proxy};

#[derive(Marshal, Demarshal, MarshalUpdate)]
#[marshal(magic = b"BM")]
pub struct Packet {
    #[marshal(bits = 7, align = 1)]
    pub data: u8,
    pub rest: u16,
}

#[derive(Proxy)]
pub struct Wrapper(String);

#[derive(Proxy)]
#[proxy(no_clone)]
pub struct Unique(String);

pub fn proxy() -> Wrapper {
    let mut wrapper = Wrapper::from(String::from("abc"));
    wrapper.push('d');
    wrapper.clone()
}

pub fn update(packet: &mut Packet) {
    packet.update(&mut ());
}
