use wings::{export_type, system_trait};

#[export_type]
pub struct Payload {
    pub amount: u64,
}

#[system_trait]
pub trait Api {
    fn count(&mut self, offset: u32) -> u64;
}

pub const VERSION: wings::marshal::Version = wings::marshal::crate_version!();

pub fn export_metadata() -> wings::marshal::StaticExportedType {
    <Payload as wings::marshal::ExportType>::TYPE
}
