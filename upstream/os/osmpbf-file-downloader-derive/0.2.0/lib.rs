use file_downloader::{DownloadLink, FileDownloader, Md5DownloadLink};
use osmpbf_file_downloader_derive::OsmPbfFileDownloader;

#[derive(OsmPbfFileDownloader)]
pub enum Region {
    #[geofabrik(spain = "valencia-latest.osm.pbf")]
    Valencia,
}

#[derive(OsmPbfFileDownloader)]
pub enum Download {
    Regional(Region),
    Named { region: Region },
}

pub fn link(value: &Download) -> (&str, Option<std::borrow::Cow<'_, str>>) {
    (value.download_link(), value.md5_download_link())
}

pub fn is_downloader(value: &Download) -> &impl FileDownloader {
    value
}
