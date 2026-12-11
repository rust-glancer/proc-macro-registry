use strict_encoding::{StrictDecode, StrictDumb, StrictEncode, StrictType};

pub const LIB: &str = "Example";

#[derive(StrictType, StrictDumb, StrictEncode, StrictDecode)]
#[strict_type(lib = LIB, dumb = Self(3))]
pub struct Value(pub u8);

#[derive(StrictType, StrictDumb)]
#[strict_type(lib = LIB)]
pub struct Record {
    #[strict_type(rename = "id")]
    pub identifier: u16,
}
