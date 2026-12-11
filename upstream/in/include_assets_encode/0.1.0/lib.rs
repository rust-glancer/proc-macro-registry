use include_assets::{EnumArchive, NamedArchive};

#[derive(include_assets::AssetEnum)]
#[archive(base_path = "assets", compression = "uncompressed")]
pub enum Asset {
    #[asset(path = "message.txt")]
    Message,
}

pub fn named() -> NamedArchive {
    NamedArchive::load(include_assets::include_dir!(
        "assets",
        compression = "zstd",
        level = 22
    ))
}

pub fn numbered() -> EnumArchive<Asset> {
    EnumArchive::load()
}
