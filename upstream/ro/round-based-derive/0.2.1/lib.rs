pub use round_based as network;

#[derive(round_based::ProtocolMessage)]
pub enum Message {
    First(Request),
    Second(Reply),
}

#[derive(round_based::ProtocolMessage)]
#[protocol_message(root = crate::network)]
pub enum Aliased {
    First(Reply),
}

pub struct Request(pub u32);
pub struct Reply(pub u32);

#[derive(round_based::ProtocolMessage)]
#[repr(u8)]
pub enum Explicit {
    First(u8) = 4,
    Second(u16) = 8,
}

const _: () = {
    assert!(<Explicit as round_based::RoundMessage<u8>>::ROUND == 0);
    assert!(<Explicit as round_based::RoundMessage<u16>>::ROUND == 1);
};
