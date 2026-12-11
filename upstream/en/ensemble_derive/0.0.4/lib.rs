use ensemble::Model;

#[derive(Debug, Model)]
pub struct Record {
    pub id: u64,
    pub name: String,
}

#[derive(Debug, Model)]
#[ensemble(table = "contacts")]
pub struct Contact {
    #[model(primary)]
    pub key: String,
    pub name: String,
}

#[derive(ensemble_derive::Column)]
pub struct Definition {
    #[builder(init)]
    kind: u8,
    #[builder(skip)]
    internal: bool,
    label: Option<String>,
    #[builder(into)]
    count: Option<u16>,
}

pub fn definition() -> Definition {
    Definition::new(1).label("name").count(42u8)
}
