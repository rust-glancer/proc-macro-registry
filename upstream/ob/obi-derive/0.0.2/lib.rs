use obi::{OBIDecode, OBIEncode, OBISchema};

#[derive(OBIDecode, OBIEncode, OBISchema)]
pub struct Frame {
    pub size: u32,
    pub header: String,
}

#[derive(OBIDecode, OBIEncode, OBISchema)]
pub struct Value(pub u64);

#[derive(OBIDecode, OBIEncode, OBISchema)]
pub struct Empty;
