use std::borrow::Cow;
use strong_xml::{XmlRead, XmlResult, XmlWrite};

#[derive(XmlRead, XmlWrite)]
#[xml(tag = "node")]
pub struct Node<'a> {
    #[xml(attr = "key")]
    key: Cow<'a, str>,
    #[xml(flatten_text = "name", default)]
    name: String,
}

pub fn roundtrip(input: &str) -> XmlResult<String> {
    Node::from_str(input)?.to_string()
}
