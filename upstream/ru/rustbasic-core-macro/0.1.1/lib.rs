use rustbasic_core::rust_embed::{EmbeddedFile, RustEmbed};

#[derive(RustEmbed)]
#[folder = "assets"]
pub struct Assets;

#[rustbasic_core::async_trait]
pub trait Loader {
    async fn load(&self) -> Option<EmbeddedFile>;
}

#[rustbasic_core::async_trait]
impl Loader for Assets {
    async fn load(&self) -> Option<EmbeddedFile> {
        Assets::get("hello.txt")
    }
}
