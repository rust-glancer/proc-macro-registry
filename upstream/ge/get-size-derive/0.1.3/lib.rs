use get_size::GetSize;

#[derive(GetSize)]
pub struct Packet {
    pub bytes: Vec<u8>,
    #[get_size(ignore)]
    pub internal: u64,
    #[get_size(size = 7)]
    pub names: Vec<String>,
    #[get_size(size_fn = measure)]
    pub cache: Vec<u8>,
}

fn measure(value: &[u8]) -> usize {
    value.len()
}

pub fn check(packet: &Packet) -> usize {
    packet.get_heap_size()
}

#[derive(GetSize)]
pub enum Event {
    Named { bytes: Vec<u8>, tag: String },
    Tuple(String),
    Empty,
}

pub fn event_heap_size(event: &Event) -> usize {
    event.get_heap_size()
}
