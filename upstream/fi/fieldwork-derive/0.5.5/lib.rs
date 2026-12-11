#[derive(fieldwork::Fieldwork)]
#[fieldwork(get, get_mut, set, take)]
pub struct Account {
    pub name: String,
    #[field(set = false)]
    pub id: u32,
    pub alias: Option<String>,
}

pub fn change(account: &mut Account) -> Option<String> {
    account.set_name("primary".to_string());
    let _: u32 = account.id();
    let _: Option<&mut str> = account.alias_mut();
    account.take_alias()
}
