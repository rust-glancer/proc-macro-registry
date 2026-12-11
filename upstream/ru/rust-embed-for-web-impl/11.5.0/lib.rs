use rust_embed_for_web::RustEmbed;

#[derive(RustEmbed)]
#[folder = "assets"]
pub struct Assets;

pub fn get(path: &str) -> Option<<Assets as RustEmbed>::File> {
    <Assets as RustEmbed>::get(path)
}
