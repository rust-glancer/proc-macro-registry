use proc_contra::{Deserialize, Serialize};

#[derive(Deserialize, Serialize)]
pub enum Mode {
    Quiet,
    Loud,
}

#[derive(Deserialize, Serialize)]
pub struct Setting {
    pub value: String,
}
