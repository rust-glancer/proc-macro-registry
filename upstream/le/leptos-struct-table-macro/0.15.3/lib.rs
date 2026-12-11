#[derive(Clone, leptos_struct_table::TableRow)]
pub struct Person {
    pub name: String,
    #[table(skip)]
    pub internal: bool,
    pub age: u32,
}
