pub mod err {
    pub type Error = Box<dyn std::error::Error>;
}

#[revision::revisioned(revision = 1)]
#[derive(surrealdb_derive::Store)]
pub struct Record {
    pub id: u32,
}

#[derive(serde::Serialize, serde::Deserialize, surrealdb_derive::Key)]
pub struct BorrowedKey<'a>(pub &'a str);

#[derive(serde::Serialize, serde::Deserialize, surrealdb_derive::Key)]
pub struct OwnedKey(pub u32);
