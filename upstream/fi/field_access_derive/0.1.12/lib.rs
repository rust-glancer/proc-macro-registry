use field_access::{AnyFieldAccess, FieldAccess};

#[derive(FieldAccess)]
pub struct Settings<T: 'static> {
    enabled: bool,
    data: T,
}

pub fn get_fields(settings: &Settings<u32>) -> &'static [&'static str] {
    settings.field_names()
}
