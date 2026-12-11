use ark_serialize::{CanonicalDeserialize, CanonicalSerialize};
use tagged_base64::{tagged, TaggedBase64, Tb64Error};

const TAG: &str = "PAYLOAD";

#[tagged(TAG, compressed, checked)]
#[derive(CanonicalSerialize, CanonicalDeserialize)]
pub struct Payload(pub u64);

pub fn write(value: &Payload) -> TaggedBase64 {
    value.into()
}

pub fn parse(value: &str) -> Result<Payload, Tb64Error> {
    value.parse()
}
