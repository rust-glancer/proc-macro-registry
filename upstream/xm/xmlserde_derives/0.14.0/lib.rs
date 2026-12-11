use xmlserde::XmlValue;
use xmlserde_derives::{XmlDeserialize, XmlEnumValue, XmlSerialize};

#[derive(XmlDeserialize, XmlSerialize)]
#[xmlserde(root = b"record", alias(b"old-record"))]
pub struct Record {
    #[xmlserde(name = b"id", ty = "attr")]
    pub id: u32,
}

#[derive(XmlEnumValue)]
pub enum State {
    #[xmlserde(rename = "start")]
    Start,
    #[xmlserde(map = ["ready", "ok"])]
    Ready,
    #[xmlserde(other)]
    Other(String),
}
