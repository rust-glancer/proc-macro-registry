use speedy::{Readable as ReadWire, Writable as WriteWire};

#[derive(Debug, PartialEq, ReadWire, WriteWire)]
pub struct Packet {
    pub count: u8,
    #[speedy(length = count)]
    pub payload: Vec<u8>,
}

#[derive(Debug, PartialEq, ReadWire, WriteWire)]
#[speedy(tag_type = u8)]
pub enum Control {
    #[speedy(tag = 9)]
    Start(u8),
    #[speedy(tag = 10)]
    Stop,
}

#[test]
fn renamed_derives_read_and_write_packets() {
    let packet = Packet {
        count: 3,
        payload: vec![1, 2, 3],
    };
    let bytes = packet.write_to_vec().unwrap();
    assert_eq!(bytes, [3, 1, 2, 3]);
    assert_eq!(Packet::read_from_buffer(&bytes).unwrap(), packet);

    let control = Control::Start(4);
    let bytes = control.write_to_vec().unwrap();
    assert_eq!(bytes, [9, 4]);
    assert_eq!(Control::read_from_buffer(&bytes).unwrap(), control);
}
