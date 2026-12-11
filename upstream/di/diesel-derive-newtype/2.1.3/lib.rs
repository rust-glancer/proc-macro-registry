use diesel::deserialize::{FromSql, Queryable};
use diesel::query_builder::QueryId;
use diesel::serialize::ToSql;
use diesel::sql_types::{BigInt, Text};
use diesel::sqlite::Sqlite;
use diesel_derive_newtype::DieselNewType;

#[derive(Debug, DieselNewType)]
pub struct Username(String);

#[derive(Debug, DieselNewType)]
#[diesel_newtype(try_from = i64)]
pub struct Id(i64);

impl TryFrom<i64> for Id {
    type Error = std::io::Error;

    fn try_from(value: i64) -> Result<Self, Self::Error> {
        if value < 0 {
            return Err(std::io::Error::other("expected a nonnegative ID"));
        }
        Ok(Self(value))
    }
}

#[allow(dead_code)]
fn check_traits() {
    fn accepts_username<T: FromSql<Text, Sqlite> + ToSql<Text, Sqlite> + QueryId>() {}
    fn accepts_id<T: Queryable<BigInt, Sqlite, Row = i64> + ToSql<BigInt, Sqlite> + QueryId>() {}
    accepts_username::<Username>();
    accepts_id::<Id>();
}
