#[derive(Debug, serde::Serialize, serde::Deserialize, libafl_bolts::SerdeAny)]
pub struct Descriptor {
    identifier: u32,
}

#[derive(libafl_derive::Display)]
pub struct Label {
    title: String,
    aliases: Vec<String>,
    priority: Option<u8>,
}

pub fn accepts_serde_any(_: &dyn libafl_bolts::serdeany::SerdeAny) {}

pub fn signatures(descriptor: &Descriptor, label: &Label) -> String {
    accepts_serde_any(descriptor);
    label.to_string()
}
