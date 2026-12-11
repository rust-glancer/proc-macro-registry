#[derive(xml_struct::XmlSerialize)]
pub struct Node {
    #[xml_struct(attribute)]
    pub id: u32,
    pub child: String,
}

#[derive(xml_struct::XmlSerialize)]
#[xml_struct(text)]
pub enum Mode {
    Full,
    Compact,
}
