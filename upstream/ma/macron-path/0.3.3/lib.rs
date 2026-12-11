use macron::path;
use std::path::PathBuf;

pub fn paths(folder: &str, suffix: &str) -> (PathBuf, PathBuf, PathBuf) {
    (
        path!(),
        path!("{}/output.{extension}", folder, extension = suffix),
        path!(folder),
    )
}
