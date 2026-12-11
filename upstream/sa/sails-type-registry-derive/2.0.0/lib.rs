use sails_type_registry_derive::TypeInfo;

#[derive(TypeInfo)]
pub struct Info {
    pub code: u32,
}
