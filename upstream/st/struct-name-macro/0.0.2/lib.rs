use struct_name::StructName;
use struct_name_macro::StructName;

#[derive(StructName)]
pub struct Record;

#[derive(StructName)]
pub enum Event {
    Started,
}

pub fn name() -> &'static str {
    Record::struct_name()
}
