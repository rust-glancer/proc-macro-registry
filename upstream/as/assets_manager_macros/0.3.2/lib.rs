use assets_manager::{Asset, FileAsset};

#[derive(Asset, serde::Deserialize)]
#[asset_format = "json"]
pub struct Settings {
    pub fps: u32,
}

#[derive(Asset)]
#[asset_format = "txt"]
pub struct Count(u64);

impl std::str::FromStr for Count {
    type Err = std::num::ParseIntError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        text.parse().map(Self)
    }
}

pub fn asset_extensions() -> (&'static [&'static str], &'static [&'static str]) {
    (Settings::EXTENSIONS, Count::EXTENSIONS)
}

pub static EMBEDDED: assets_manager::source::RawEmbedded<'static> =
    assets_manager::source::embed!("assets");
