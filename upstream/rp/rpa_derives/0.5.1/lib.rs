pub mod schema {
    diesel::table! {
        heroes (id) {
            id -> Varchar,
            first_name -> Varchar,
            last_name -> Varchar,
        }
    }
}

use rpa::Rpa;

#[derive(
    Clone,
    serde::Serialize,
    serde::Deserialize,
    diesel::AsChangeset,
    diesel::Queryable,
    diesel::QueryableByName,
    diesel::Insertable,
    Rpa,
)]
#[table_name = "heroes"]
pub struct Hero {
    pub id: String,
    pub first_name: String,
    pub last_name: String,
}
