use haste_reflect::{MetaValue, derive::Reflect};

#[derive(Reflect)]
#[fhir_type = "Patient"]
pub struct Patient {
    #[rename_field = "activeFlag"]
    pub active: Option<bool>,
    pub name: String,
}

#[derive(Reflect)]
pub enum Resource {
    Patient(Patient),
}
