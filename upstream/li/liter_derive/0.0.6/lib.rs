use liter::{database, Table, Value};

#[derive(Value)]
pub struct Mailing {
    pub street: String,
    pub unit: i64,
}

#[derive(Table)]
pub struct Person {
    #[key]
    pub id: i64,
    pub name: String,
}

#[database]
pub struct Store(Person);

pub fn primary_key(value: &Person) -> &i64 {
    use liter::table::HasKey;
    value.get_key()
}

pub fn open() -> liter::util::SqlResult<Store> {
    Store::create_in_memory()
}
