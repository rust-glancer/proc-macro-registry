use ssz::{Decode, DecodeError, Encode};

#[derive(ssz_derive::Encode, ssz_derive::Decode)]
pub struct Record {
    pub number: u64,
    #[ssz(skip_serializing, skip_deserializing)]
    pub cached: String,
}

#[derive(ssz_derive::Encode, ssz_derive::Decode)]
#[ssz(enum_behaviour = "tag")]
pub enum Mode {
    Read,
    Write,
}

pub fn roundtrip(record: &Record, mode: &Mode) -> Result<(Record, Mode), DecodeError> {
    Ok((
        Record::from_ssz_bytes(&record.as_ssz_bytes())?,
        Mode::from_ssz_bytes(&mode.as_ssz_bytes())?,
    ))
}

#[derive(ssz_derive::Encode, ssz_derive::Decode)]
#[ssz(struct_behaviour = "transparent")]
pub struct Transparent(u32);

pub fn fixed_lengths() -> (usize, usize) {
    (
        <Mode as Encode>::ssz_fixed_len(),
        <Transparent as Decode>::ssz_fixed_len(),
    )
}

ssz::four_byte_option_impl!(codec, u64);

#[derive(ssz_derive::Encode)]
pub struct Legacy {
    #[ssz(with = codec)]
    pub number: Option<u64>,
}
