use resolute::{FromRow, PgComposite, PgDomain, PgEnum};

#[derive(FromRow)]
pub struct Entry {
    #[from_row(rename = "entry_id")]
    pub id: i32,
    #[from_row(try_from = "i32")]
    pub retries: u16,
    #[from_row(default)]
    pub enabled: bool,
}

#[derive(PgComposite)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

#[derive(PgEnum)]
pub enum Status {
    Ready,
    Waiting,
}

#[derive(PgDomain)]
pub struct Email(pub String);
