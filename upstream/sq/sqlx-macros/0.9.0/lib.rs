use sqlx::{Decode, Encode, Sqlite, Type};

#[derive(Type)]
#[sqlx(transparent)]
pub struct Key {
    pub raw: i64,
}

#[derive(sqlx::Encode, sqlx::Decode)]
pub struct Codec(pub i64);

#[derive(Type)]
#[repr(i16)]
pub enum Status {
    Waiting = 1,
    Ready = 2,
}

fn codecs<T: for<'r> Decode<'r, Sqlite> + for<'q> Encode<'q, Sqlite>>() {}
fn database_type<T: Type<Sqlite>>() {}

const _: fn() = codecs::<Key>;
const _: fn() = database_type::<Key>;
const _: fn() = codecs::<Codec>;
const _: fn() = codecs::<Status>;
const _: fn() = database_type::<Status>;

pub mod from_row;

pub static MIGRATOR: sqlx::migrate::Migrator = sqlx::migrate!("./migrations");

#[sqlx::test]
#[ignore]
async fn smoke() -> sqlx::Result<()> {
    Ok(())
}
