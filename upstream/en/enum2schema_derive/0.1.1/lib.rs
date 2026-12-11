use enum2schema::Schema;

#[derive(Schema)]
pub struct Settings {
    #[serde(rename = "user")]
    pub name: String,
    pub value: Option<u16>,
}

#[derive(Schema)]
#[schema(string_enum)]
pub enum Status {
    Open,
    #[serde(rename = "closed")]
    Closed,
}
