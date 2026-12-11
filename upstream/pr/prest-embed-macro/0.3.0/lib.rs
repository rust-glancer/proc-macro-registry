use prest_embed_macro::Embed;

#[derive(Embed)]
#[folder = "assets/"]
#[prefix = "site/"]
pub struct Files;

pub fn get(name: &str) -> Option<prest::embed::EmbeddedFile> {
    Files::get(name)
}
