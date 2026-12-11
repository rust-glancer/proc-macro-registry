use include_dir::{Dir, include_dir as embed};

pub static ASSETS: Dir<'static> = embed!("$CARGO_MANIFEST_DIR/assets");

pub fn read_asset() -> Option<&'static str> {
    ASSETS.get_file("example.txt")?.contents_utf8()
}
