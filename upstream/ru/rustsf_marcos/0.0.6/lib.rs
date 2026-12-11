use rustsf_marcos::{CreatedDate, def_sobject};

#[def_sobject(sobject_type = "Account")]
pub struct Account {
    pub title: String,
}

#[def_sobject(sobject_type = "Contact", fields = "owner")]
pub struct Contact {}

#[derive(CreatedDate)]
pub struct Ticket<T: Copy> {
    pub created_date: String,
    pub value: T,
}
