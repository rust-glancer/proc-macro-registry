use log::debug;
use std::str::FromStr;

pub struct Attribute<'a> {
    pub key: &'a [u8],
    pub value: &'a [u8],
}

type MetricsResult<T> = Result<T, Box<dyn std::error::Error>>;
type Attributes<'a> = Vec<MetricsResult<Attribute<'a>>>;

pub trait FromXmlAttributes {
    fn from_xml_attributes(attrs: Attributes) -> MetricsResult<Self>
    where
        Self: Sized;
}

#[derive(xml_attributes_derive::FromXmlAttributes)]
pub struct Status {
    pub label: String,
    pub count: u64,
}
