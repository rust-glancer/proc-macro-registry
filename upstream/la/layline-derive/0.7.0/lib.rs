use layline_derive::{Dispatch, FieldCodec, Layout, Message};

#[derive(Layout, Debug, Clone, PartialEq)]
#[layout(bytes = 2)]
pub struct Frame {
    pub code: u16,
}

#[derive(FieldCodec)]
#[bits(15)]
pub struct Track(pub u16);

#[derive(Dispatch)]
#[dispatch(id = u16)]
pub enum Payload {
    #[value(4)]
    Sample(Frame),
    #[other]
    Unknown { id: u16, body: Vec<u8> },
}

#[derive(Message)]
#[message(endian = be)]
pub struct Header {
    #[len(prefix = u8)]
    #[text]
    pub key: String,
}
