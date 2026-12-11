use typescript_type_def::{TypeDef, type_expr::TypeInfo};

#[derive(TypeDef)]
#[serde(rename = "Message")]
pub struct Packet {
    #[serde(rename = "authorId")]
    pub author: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default)]
    pub body: String,
}

#[derive(TypeDef)]
pub struct Empty;

pub const PACKET: TypeInfo = Packet::INFO;
pub const EMPTY: TypeInfo = Empty::INFO;
