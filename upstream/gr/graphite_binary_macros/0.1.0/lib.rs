use graphite_binary::slice_serialization::{
    slice_serializable, GreedyBlob, Single, SliceSerializable,
};

slice_serializable! {
    #[derive(Clone)]
    pub struct Packet {
        pub code: u8 as Single,
        flag: bool as packed!(),
    }
}

slice_serializable! {
    pub struct Borrowed<'input> {
        pub payload: &'input [u8] as GreedyBlob,
    }
}

slice_serializable! {
    pub enum Message {
        Code { number: u8 as Single },
        End {},
    }
}

slice_serializable! {
    pub enum BorrowedMessage<'input> {
        Bytes { data: &'input [u8] as GreedyBlob },
    }
}

pub fn read_packet(bytes: &[u8]) -> anyhow::Result<(u8, bool)> {
    Packet::read_fully(&mut &*bytes).map(|packet| (packet.code, packet.flag))
}
