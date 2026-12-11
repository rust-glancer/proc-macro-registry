use tokio_postgres_utils::{FromRow, TryFromRow};

#[derive(FromRow)]
pub struct Player {
    #[column(rename = "user_name")]
    pub name: String,
    #[column(skip)]
    pub cached: u32,
}

#[derive(TryFromRow)]
pub struct Contact(pub String, pub String);

#[derive(TryFromRow)]
pub struct User {
    #[column(flatten)]
    pub contact: Contact,
    pub id: i32,
}

#[derive(FromRow)]
pub struct Coordinates(pub i32, pub i32);
