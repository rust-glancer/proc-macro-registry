#[derive(grorm::DeriveModel)]
#[table = "people"]
#[primary_key = "key"]
pub struct Person {
    pub key: i64,
    pub name: String,
}

#[derive(grorm::DeriveTable)]
#[table_name = "events"]
pub struct Event;
