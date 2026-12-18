pub use scale_decode as scale;

#[derive(scale_decode::DecodeAsType)]
pub struct Packet {
    pub id: u64,
    #[codec(skip)]
    pub cache: Vec<u8>,
}

fn check_fields<T: scale_decode::DecodeAsFields>() {}

const _: fn() = check_fields::<Packet>;

#[derive(scale::DecodeAsType)]
#[decode_as_type(crate_path = crate::scale)]
pub enum Message {
    Empty,
    Data(#[decode_as_type(skip)] u8),
}

#[derive(scale::DecodeAsType)]
#[decode_as_type(crate_path = "crate::scale")]
pub struct Status {
    pub code: u8,
}
