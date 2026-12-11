use struct_field_names_as_array::{FieldNamesAsArray, FieldNamesAsSlice};

#[derive(FieldNamesAsArray, FieldNamesAsSlice)]
#[field_names_as_slice(rename_all = "camelCase")]
pub struct Row<T> {
    pub first_name: T,
    #[field_names_as_array(skip)]
    #[field_names_as_slice(skip)]
    pub hidden: bool,
    pub last_name: T,
}

pub const NAMES: [&str; 2] = Row::<String>::FIELD_NAMES_AS_ARRAY;
pub const LABELS: &[&str] = Row::<String>::FIELD_NAMES_AS_SLICE;
