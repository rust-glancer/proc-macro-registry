use std::fmt;

#[derive(custom_debug_derive::Debug)]
pub struct Account {
    #[debug(with = format_owner)]
    owner: String,
    #[debug(skip_if = Option::is_none)]
    label: Option<String>,
}

fn format_owner(owner: &String, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(f, "{owner}")
}

pub fn debug(account: &Account) -> String {
    format!("{account:?}")
}
