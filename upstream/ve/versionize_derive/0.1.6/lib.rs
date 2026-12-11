extern crate versionize;
extern crate versionize_derive;

use versionize::{VersionMap, Versionize, VersionizeError, VersionizeResult};
use versionize_derive::Versionize;

#[derive(Clone, Versionize)]
pub struct Snapshot {
    pub sequence: u64,
    #[version(start = 2)]
    pub name: String,
}

#[derive(Clone, Versionize)]
pub enum Entry {
    Empty,
    Key(u32),
}
