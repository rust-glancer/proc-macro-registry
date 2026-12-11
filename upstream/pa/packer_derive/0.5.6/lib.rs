use packer::Packer;

#[derive(Packer)]
#[packer(source = "Cargo.toml", prefixed = false)]
pub struct Assets;

pub fn manifest() -> Option<&'static str> {
    Assets::get_str("Cargo.toml")
}
