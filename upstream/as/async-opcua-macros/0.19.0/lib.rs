use opcua::types::{
    BinaryDecodable, BinaryEncodable, JsonDecodable, JsonEncodable, XmlDecodable, XmlEncodable,
    XmlType,
};

#[derive(
    BinaryDecodable,
    BinaryEncodable,
    JsonDecodable,
    JsonEncodable,
    XmlDecodable,
    XmlEncodable,
    XmlType,
)]
pub struct Sample {
    pub count: u32,
}

#[derive(opcua::EventField)]
pub struct ChangeField {
    pub amount: f32,
}

#[opcua::types::ua_encodable]
pub struct OtherSample {
    pub value: f32,
}
