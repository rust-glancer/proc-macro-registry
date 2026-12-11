use sqlb::HasFields;

#[derive(sqlb::Fields)]
pub struct Update {
    #[field(name = "user_name")]
    pub name: Option<String>,
    pub age: i64,
    #[field(skip)]
    pub internal: bool,
}

pub fn field_names() -> &'static [&'static str] {
    Update::field_names()
}
