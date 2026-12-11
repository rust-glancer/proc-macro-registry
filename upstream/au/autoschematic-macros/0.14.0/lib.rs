use autoschematic_core::macros::FieldTypes;
use autoschematic_macros::FieldTypes;

#[derive(FieldTypes)]
pub struct Object<T>
where
    T: Clone,
{
    pub tags: Vec<T>,
    pub name: String,
}

pub fn lookup(name: &str) -> Option<&'static str> {
    Object::<String>::field_type(name)
}
