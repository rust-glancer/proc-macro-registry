#[derive(knus::Decode)]
pub struct Service {
    #[knus(argument)]
    pub name: String,
    #[knus(property(name = "max-connections"), default = default_limit())]
    pub limit: u32,
}

fn default_limit() -> u32 {
    10
}

#[derive(knus::Decode)]
#[knus(span_type = knus::span::Span)]
pub struct Document {
    #[knus(child)]
    pub service: Service,
}

#[derive(knus::Decode)]
pub struct Options {
    #[knus(property)]
    pub hint: Option<String>,
}

#[derive(knus::DecodeScalar)]
pub enum Level {
    Off,
    Debug,
}

pub fn read() -> Result<Document, knus::Error> {
    knus::parse("settings.kdl", "service \"main\" max-connections=50")
}
