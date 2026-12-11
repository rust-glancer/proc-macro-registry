extern crate self as qexed_tcp_connect;

pub mod packet {
    pub mod encode {
        pub struct PacketWriter;

        impl PacketWriter {
            pub fn serialize<T>(&mut self, _: &T) {}
        }
    }

    pub mod decode {
        pub struct PacketReader;

        impl PacketReader {
            pub fn deserialize<T: Default>(&mut self) -> T {
                T::default()
            }
        }
    }
}

pub mod net_types {
    pub mod packet {
        use crate::packet::{decode::PacketReader, encode::PacketWriter};

        pub trait Packet {
            fn id(&self) -> u32;
            fn serialize(&self, w: &mut PacketWriter);
            fn deserialize(&mut self, r: &mut PacketReader);
            fn as_any(&self) -> &dyn std::any::Any;
        }
    }

    pub mod subdata {
        use crate::packet::{decode::PacketReader, encode::PacketWriter};

        pub trait Subdata {
            fn new() -> Self;
            fn serialize(&self, w: &mut PacketWriter);
            fn deserialize(&mut self, r: &mut PacketReader);
        }
    }
}

#[qexed_packet_macros::packet(id = 0x23)]
pub struct Message {
    flags: u8,
    len: u32,
}

#[derive(Default)]
#[qexed_packet_macros::substruct]
pub struct Header {
    kind: u32,
}
