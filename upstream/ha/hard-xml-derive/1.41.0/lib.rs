use std::borrow::Cow;

use hard_xml::{XmlRead, XmlResult, XmlWrite};

#[derive(XmlRead, XmlWrite)]
#[xml(tag = "entry", strict(unknown_attribute))]
struct Entry<'a> {
    #[xml(attr = "name")]
    name: Cow<'a, str>,
    #[xml(attr = "priority", with = "number")]
    priority: u32,
}

mod number {
    use hard_xml::{XmlError, XmlResult};

    pub fn from_xml(value: &str) -> XmlResult<u32> {
        value
            .parse()
            .map_err(|error: std::num::ParseIntError| XmlError::FromStr(error.into()))
    }

    pub fn to_xml(value: &u32) -> XmlResult<String> {
        Ok(value.to_string())
    }
}

pub fn roundtrip(input: &str) -> XmlResult<String> {
    Entry::from_str(input)?.to_string()
}
