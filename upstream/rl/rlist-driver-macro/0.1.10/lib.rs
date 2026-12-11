use std::time::SystemTime;

use rlist_driver_macro::{GetVfs, StaticCombinableFile, StaticDownloadLinkFile, VfsMeta};
use rlist_vfs::{
    combinable_dir::CombinableDir,
    static_combinable::{StaticCombinableFile, StaticDownloadLinkFile},
    VfsBasicMeta,
};

#[derive(Clone, VfsMeta, StaticDownloadLinkFile, StaticCombinableFile)]
pub struct File {
    pub name: String,
    pub size: u64,
    pub last_modified: SystemTime,
    pub links: Vec<String>,
}

#[derive(GetVfs)]
pub struct Test;

impl Test {
    async fn reload_vfs(&self) -> Result<CombinableDir<StaticCombinableFile>, String> {
        Err("fixture does not mount files".to_string())
    }
}

pub mod index {
    #[derive(serde::Deserialize)]
    pub struct Config {
        pub path: String,
    }

    #[rlist_driver_macro::rlist_driver_index]
    pub enum Drivers {
        #[rlist_driver(name = "test")]
        Test(Config),
    }
}
