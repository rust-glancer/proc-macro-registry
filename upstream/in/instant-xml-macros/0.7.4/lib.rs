use instant_xml::{FromXml, ToXml};

#[derive(ToXml, FromXml)]
#[xml(rename = "entry")]
pub struct Entry {
    #[xml(attribute)]
    pub id: u32,
    #[xml(rename = "value")]
    pub text: String,
}

#[derive(ToXml, FromXml)]
#[xml(scalar)]
pub enum Mode {
    #[xml(rename = "quiet")]
    Quiet,
    Loud,
}
