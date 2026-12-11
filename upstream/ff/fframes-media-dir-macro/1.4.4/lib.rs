use fframes::{MediaProvider, StaticMediaProvider};
use fframes_media_dir_macro::include_media_dir;

include_media_dir!(pub struct Catalogue, "./media", stereo);

pub fn witness() -> fframes::error::Result<Catalogue> {
    let catalogue = Catalogue::prepare()?;
    let _ = catalogue.get_all_audio_data();
    Ok(catalogue)
}
