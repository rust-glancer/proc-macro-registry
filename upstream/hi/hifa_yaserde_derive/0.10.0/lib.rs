use hifa_yaserde::{YaDeserialize, YaSerialize};

#[derive(Default, YaDeserialize, YaSerialize)]
pub enum Mode {
    #[default]
    Normal,
    #[yaserde(rename = "strict")]
    Strict,
}

#[derive(Default, YaDeserialize, YaSerialize)]
pub struct Record {
    pub value: String,
}
