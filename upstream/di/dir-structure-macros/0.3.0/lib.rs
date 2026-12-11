use std::path::PathBuf;

use dir_structure::traits::resolve::{DynamicHasField, resolve_path};
use dir_structure::traits::vfs::OwnedPathType;

#[derive(dir_structure::DirStructure)]
pub struct Layout {
    #[dir_structure(path = "notes.txt")]
    pub notes: String,
    pub title: String,
}

pub struct Entries;

impl DynamicHasField for Entries {
    type Inner = String;

    fn resolve_path<P: OwnedPathType>(path: P, _name: &str) -> P {
        path
    }
}

pub fn resolve(base: PathBuf) -> PathBuf {
    resolve_path!([Entries @ base]."notes.txt")
}
