pub use arctk::{err, fs};

use arctk_proc::{File, Input, Save};

#[derive(serde::Deserialize, Input)]
pub struct ExternalInput {
    pub count: u32,
}

#[derive(serde::Deserialize, File)]
pub enum LocalInput {
    One,
    Two,
}

#[derive(serde::Serialize, Save)]
pub struct OutputRecord(pub u32);
