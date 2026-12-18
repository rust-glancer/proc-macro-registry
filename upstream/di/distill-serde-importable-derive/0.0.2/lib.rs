use distill_core::TypeUuid;
use distill_importer::SerdeImportable;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, TypeUuid, SerdeImportable)]
#[uuid = "36fb2083-7195-4583-8af9-0965f10ae60d"]
pub struct Asset {
    pub version: u32,
}

pub fn as_importable(asset: Asset) -> Box<dyn SerdeImportable> {
    Box::new(asset)
}
