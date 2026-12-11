use sqlx::{Decode as DecodeSql, Encode as EncodeSql, Sqlite, Type};

#[derive(sqlx::Type)]
#[sqlx(transparent, no_pg_array)]
pub struct Key<T>(pub T)
where
    T: Clone;

#[derive(Type)]
#[repr(i16)]
pub enum Status {
    Waiting = 1,
    Ready = 2,
}

#[derive(EncodeSql, DecodeSql)]
pub struct Encoded(pub i64);

fn codecs<T: for<'r> DecodeSql<'r, Sqlite> + for<'q> EncodeSql<'q, Sqlite>>() {}
fn database_type<T: Type<Sqlite>>() {}

const _: fn() = codecs::<Key<i64>>;
const _: fn() = database_type::<Key<i64>>;
const _: fn() = codecs::<Status>;
const _: fn() = database_type::<Status>;
const _: fn() = codecs::<Encoded>;
