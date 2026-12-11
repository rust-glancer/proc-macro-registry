#[derive(day_persistence::Model, Clone, Default, PartialEq)]
#[model(table = "reading")]
pub struct Reading {
    #[model(id)]
    pub id: u32,
    #[model(column = "stored_name", index)]
    pub name: Option<String>,
    #[model(transient)]
    pub selected: bool,
}
