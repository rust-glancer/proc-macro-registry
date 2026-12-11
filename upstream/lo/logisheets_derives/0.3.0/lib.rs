use logisheets_derives::MapObj;
pub use logisheets_xmlserde::{XmlDeserialize, XmlSerialize, XmlValue};

#[derive(logisheets_derives::XmlDeserialize, logisheets_derives::XmlSerialize, Default)]
pub struct Label {
    #[xmlserde(ty = "text")]
    value: String,
}

#[derive(MapObj)]
pub struct Cell {
    index: u32,
    height: f64,
}
