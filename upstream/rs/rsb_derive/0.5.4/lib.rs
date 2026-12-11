#[derive(rsb_derive::Builder, rsb_derive::BuilderFieldNames)]
pub struct Account {
    pub name: String,
    #[default = 8080]
    pub port: u16,
    pub label: Option<String>,
}

pub fn example() -> Account {
    Account::from(AccountInit {
        name: String::from("local"),
    })
    .with_label(String::from("main"))
}

pub fn fields() -> [&'static str; 3] {
    Account::FIELD_NAMES
}
