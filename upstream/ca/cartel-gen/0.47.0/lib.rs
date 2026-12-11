cartel_gen::pg_database! {
    #[table("accounts")]
    pub struct Account {
        pub id: i64,
        pub label: String,
    }
}

pub fn label<'a>(row: &'a AccountView<'_>) -> &'a str {
    row.label
}
