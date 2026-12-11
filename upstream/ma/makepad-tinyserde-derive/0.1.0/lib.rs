use makepad_tinyserde::*;

#[derive(SerBin, DeBin, SerRon, DeRon, SerJson, DeJson)]
pub struct Packet {
    pub size: u32,
    pub value: u16,
}

pub fn check(packet: &Packet) -> (Vec<u8>, String, String) {
    (
        packet.serialize_bin(),
        packet.serialize_ron(),
        packet.serialize_json(),
    )
}
