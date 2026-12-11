#[derive(
    Clone,
    Debug,
    ketos::ForeignValue,
    ketos::FromValueClone,
    ketos::FromValueRef,
    ketos::IntoValue,
    ketos::StructValue,
)]
pub struct Entry {
    #[ketos(rename = "title")]
    pub title_text: String,
}

#[derive(Debug, ketos::ForeignValue, ketos::FromValue, ketos::IntoValue)]
pub struct Unique(pub u8);

pub fn owned(value: ketos::Value) -> Result<Unique, ketos::ExecError> {
    ketos::FromValue::from_value(value)
}

pub fn borrowed(value: &ketos::Value) -> Result<&Entry, ketos::ExecError> {
    ketos::FromValueRef::from_value_ref(value)
}

pub fn field_names() -> &'static [&'static str] {
    <Entry as ketos::StructValue>::field_names()
}
