use is_macro::Is;

#[derive(Debug, Is)]
pub enum Packet {
    #[is(name = "ready")]
    Ready,
    #[is(name = "item")]
    HasItem(String),
}

pub fn item(packet: &Packet) -> Option<&String> {
    if packet.is_item() {
        packet.as_item()
    } else {
        None
    }
}

pub fn take_item(packet: Packet) -> Option<String> {
    packet.item()
}
