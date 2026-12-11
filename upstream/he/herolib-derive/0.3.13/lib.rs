#[derive(
    herolib_derive::ToSchema, herolib_derive::FromHeroScript, herolib_derive::ToHeroScript,
)]
pub struct Configuration {
    pub name: String,
    pub port: u16,
}

#[derive(serde::Serialize, serde::Deserialize, herolib_derive::Otoml)]
pub struct Options {
    pub port: u16,
}

pub fn to_wire(options: &Options) -> Result<String, herolib_osis::OtomlError> {
    options.dump_otoml()
}
