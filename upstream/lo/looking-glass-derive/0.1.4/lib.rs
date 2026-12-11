use looking_glass::{StructInstance, Typed};
use looking_glass_derive::Instance;

#[derive(Instance, Clone, PartialEq)]
pub struct Record {
    pub name: String,
    #[field(skip)]
    pub cache: u32,
}

pub fn has_name(record: &Record) -> bool {
    let value = record.as_value();
    let instance = value
        .as_reflected_struct()
        .expect("record reflects a struct");
    instance.get_value("name").is_some() && record.get_value("cache").is_none()
}
