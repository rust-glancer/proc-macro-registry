use topcoat::asset::{Asset, asset};

const FILE_NAME: &str = "renamed";

const fn media_type() -> &'static str {
    "text/plain"
}

pub const REMOTE: Asset = asset!("https://example.invalid/logo.svg");
pub const LOCAL: Asset = asset!(
    "./sample.txt",
    rename: FILE_NAME,
    content_type: media_type(),
);
