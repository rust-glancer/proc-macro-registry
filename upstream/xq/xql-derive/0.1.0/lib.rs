use xql_derive::Schema;

#[derive(Schema)]
pub struct Person {
    pub id: u64,
    pub(crate) name: String,
}
