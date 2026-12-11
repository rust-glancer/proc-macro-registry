use std::borrow::Cow;

#[derive(rust_embed::Embed)]
#[folder = "assets"]
#[prefix = "static/"]
#[include = "*.txt"]
#[exclude = "draft.txt"]
#[metadata_only = true]
pub struct Assets;

use rust_embed as runtime;

#[derive(runtime::RustEmbed)]
#[folder = "assets"]
#[crate_path = "crate::runtime"]
pub struct AliasedAssets;

pub fn methods(file_path: &str) -> Option<rust_embed::EmbeddedFile> {
    let _: Vec<Cow<'static, str>> = Assets::iter().collect();
    let _ = <AliasedAssets as rust_embed::RustEmbed>::iter();
    let _ = <Assets as rust_embed::RustEmbed>::get(file_path);
    Assets::get(file_path)
}
