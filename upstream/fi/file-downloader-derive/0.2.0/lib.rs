use file_downloader::{DownloadLink, FileDownloader, Md5DownloadLink};
use file_downloader_derive::FileDownloader;

#[derive(FileDownloader)]
pub enum Region {
    #[download_link("https://example.com/valencia-latest.osm.pbf")]
    Valencia,
}

#[derive(FileDownloader)]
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
