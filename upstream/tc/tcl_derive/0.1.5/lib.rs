use serde::Deserialize;
use tcl::{from_obj, Obj, TryFromDe};

#[derive(Deserialize, TryFromDe)]
pub struct Entry {
    pub value: String,
}

pub fn decode(input: Obj) -> Result<Entry, tcl::error::DeError> {
    input.try_into()
}
