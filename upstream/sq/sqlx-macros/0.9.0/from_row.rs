use sqlx::{FromRow as SqlxFromRow, sqlite::SqliteRow};

#[derive(Default, sqlx::FromRow)]
#[sqlx(default, rename_all = "camelCase")]
pub struct NamedRow {
    pub account_id: i64,
    #[sqlx(rename = "handle", default)]
    pub username: String,
}

#[derive(Default)]
pub struct LocalValue;

#[derive(SqlxFromRow)]
pub struct Details {
    #[sqlx(flatten)]
    pub account: NamedRow,
    #[sqlx(skip)]
    pub local: LocalValue,
    #[sqlx(json)]
    pub settings: Vec<String>,
    #[sqlx(json(nullable))]
    pub labels: Option<Vec<String>>,
}

#[derive(SqlxFromRow)]
pub struct Borrowed<'row>(#[sqlx(skip)] pub &'row str);

#[derive(SqlxFromRow)]
pub struct Tuple<T>(pub T)
where
    T: Clone;

pub type SourceId = i64;

#[derive(SqlxFromRow)]
pub struct Converted {
    #[sqlx(try_from = "crate::from_row::SourceId")]
    pub id: u64,
}

pub fn from_named_row(row: &SqliteRow) -> sqlx::Result<Details> {
    Details::from_row(row)
}

pub fn from_tuple_row(row: &SqliteRow) -> sqlx::Result<Tuple<i64>> {
    Tuple::from_row(row)
}

pub fn from_borrowed_row(row: &SqliteRow) -> sqlx::Result<Borrowed<'_>> {
    Borrowed::from_row(row)
}

pub fn from_converted_row(row: &SqliteRow) -> sqlx::Result<Converted> {
    Converted::from_row(row)
}

#[derive(SqlxFromRow)]
pub struct Checked {
    #[sqlx(try_from = "i64")]
    pub id: u64,
}

#[derive(SqlxFromRow)]
pub struct Generic<'db, T: Clone, const N: usize = 2>
where
    T: Send,
{
    pub name: &'db str,
    pub value: T,
    #[sqlx(skip)]
    pub marker: std::marker::PhantomData<[T; N]>,
}

pub fn checked(row: &SqliteRow) -> sqlx::Result<Checked> {
    Checked::from_row(row)
}

pub fn generic(row: &SqliteRow) -> sqlx::Result<Generic<'_, i64>> {
    Generic::from_row(row)
}

#[derive(sqlx::Type)]
#[sqlx(type_name = "state", rename_all = "snake_case")]
pub enum State {
    NewItem,
    #[sqlx(rename = "done")]
    Complete,
}

#[derive(sqlx::Type)]
#[sqlx(transparent)]
pub struct Bytes<T: Copy, const N: usize = 8>(pub [T; N]);

#[derive(sqlx::Encode)]
pub struct Label<'text>(pub &'text str);

fn can_encode<T: for<'q> sqlx::Encode<'q, sqlx::Sqlite>>() {}
const _: fn() = can_encode::<State>;
fn encode_label<T: sqlx::Encode<'static, sqlx::Sqlite>>() {}
const _: fn() = encode_label::<Label<'static>>;

#[sqlx::test(migrator = "crate::MIGRATOR")]
#[ignore]
async fn managed(pool: sqlx::SqlitePool) -> sqlx::Result<()> {
    pool.close().await;
    Ok(())
}
