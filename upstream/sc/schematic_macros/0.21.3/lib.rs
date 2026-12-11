#[derive(schematic::Config)]
pub struct Settings {
    pub enabled: bool,
    pub label: Option<String>,
}

#[derive(schematic::ConfigEnum)]
pub enum Level {
    #[variant(rename = "info", alias = "notice")]
    Info,
    Error,
}

#[derive(schematic::Schematic)]
#[schematic(rename = "Record")]
pub struct RecordSchema {
    pub value: String,
}
