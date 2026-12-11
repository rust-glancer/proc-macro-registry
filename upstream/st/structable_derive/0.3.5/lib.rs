use structable::{StructTable, StructTableOptions};

#[derive(StructTable)]
pub struct Record {
    #[structable(title = "Key", wide, optional)]
    pub name: Option<String>,
    pub count: u32,
}
