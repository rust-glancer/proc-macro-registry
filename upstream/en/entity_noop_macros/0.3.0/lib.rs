use entity::vendor::macros::{serde::Serialize, typetag};

#[derive(Serialize)]
pub struct Record {
    #[serde(skip)]
    pub internal: String,
}

#[typetag::serde(name = "row")]
pub trait Row {}
