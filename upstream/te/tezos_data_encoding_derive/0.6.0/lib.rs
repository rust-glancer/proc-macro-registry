use tezos_data_encoding::enc::BinWriter;
use tezos_data_encoding::encoding::{Encoding, HasEncoding};
use tezos_data_encoding::nom::NomReader;

const LEN: usize = 4;

#[derive(HasEncoding, NomReader, BinWriter)]
pub struct Packet {
    pub number: u32,
    #[encoding(sized = "LEN", bytes)]
    pub data: Vec<u8>,
    #[encoding(skip)]
    pub internal: bool,
}

#[derive(HasEncoding, NomReader, BinWriter)]
pub struct Container<T>
where
    T: HasEncoding + for<'a> NomReader<'a> + BinWriter,
{
    pub value: T,
}

pub fn transfer() -> (Packet, Encoding) {
    let packet = Container {
        value: Packet {
            number: 8,
            data: vec![0; LEN],
            internal: true,
        },
    };
    let mut bytes = Vec::new();
    packet.bin_write(&mut bytes).expect("packet encodes");
    let (_, decoded) = Container::<Packet>::nom_read(&bytes).expect("packet decodes");
    (decoded.value, Packet::encoding())
}
