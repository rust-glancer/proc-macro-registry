#![cfg(test)]

use laravel::db::{self, AssertSqlSafe, Embed, FromRow};

#[derive(FromRow)]
struct Record {
    #[db(rename = "b")]
    bar: u32,
    #[db(json)]
    data: Option<String>,
}

#[derive(Clone, Embed)]
pub struct Address {
    pub zip: String,
    country: Option<String>,
}

#[test]
fn row_and_embed_have_the_expected_public_types() {
    let _: fn(&db::Row) -> laravel::Result<Record> = Record::from_row;
    let _: fn(AddressColumns<()>, &Address) -> db::Condition = AddressColumns::<()>::eq;

    let sql = String::from("1 = 1");
    let _: db::Raw = db::raw!(AssertSqlSafe(sql));
}

db::migrations!(fn migrations = "migrations");

fn default_query() -> db::Query<'static> {
    db::query!("SELECT 1")
}

fn query_on_transaction<'tx>(tx: &'tx mut db::Transaction<'_>) -> db::Query<'tx> {
    db::query!(tx, "SELECT 1")
}

fn schema() -> db::SchemaDumps {
    db::schema!("database/schema")
}

mod queue_migration {
    laravel::queue::tables!();
}

mod session_migration {
    laravel::session::table!();
}

mod feature_migration {
    laravel::feature::table!();
}

mod workflow_migration {
    laravel::workflow::tables!();
}

use laravel::model::__serde as serde;

#[derive(Clone, serde::Serialize, serde::Deserialize, db::Json)]
#[serde(crate = "serde")]
struct Settings {
    limit: u32,
}

#[derive(serde::Serialize, serde::Deserialize, laravel::Enum)]
#[serde(crate = "serde")]
enum Status {
    Pending,
    Done,
}

#[derive(laravel::Newtype)]
struct UserId(u64);

#[db::seeder(default, without_events)]
async fn seed_records() -> laravel::Result<()> {
    Ok(())
}

#[test]
fn column_bindings() {
    use laravel::db::Decode;

    let _: fn(&db::Row, usize) -> laravel::Result<Settings> = Settings::decode;
    let _: fn(&db::Row, usize) -> laravel::Result<Status> = Status::decode;
    let _: fn(&db::Row, usize) -> laravel::Result<UserId> = UserId::decode;
}
