use scale_encode::{EncodeAsFields, EncodeAsType};

#[derive(EncodeAsType)]
pub struct Record<T> {
    pub value: T,
    #[codec(skip)]
    pub local: u32,
}

#[derive(EncodeAsType)]
pub enum Data {
    Empty,
    Value(u32),
}

#[derive(EncodeAsType)]
#[encode_as_type(trait_bounds = "")]
pub struct Marker<T> {
    #[codec(skip)]
    pub local: T,
    pub enabled: bool,
}

pub fn as_fields<T: EncodeAsType>(record: Record<T>) -> impl EncodeAsFields {
    record
}
