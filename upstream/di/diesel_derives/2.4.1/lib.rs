use diesel::{
    deserialize::{self, FromSql, FromSqlRow, Queryable},
    expression::{Selectable, ValidGrouping, is_aggregate},
    query_builder::QueryId,
    sql_types::{Integer, Text},
    sqlite::{Sqlite, SqliteValue},
};

diesel::table! {
    books (id) {
        id -> Integer,
        title -> Text,
    }
}

#[derive(Queryable)]
pub struct RawBook {
    pub id: i32,
    #[diesel(deserialize_as = String)]
    pub title: Box<str>,
}

#[derive(Queryable, Selectable)]
#[diesel(table_name = books)]
pub struct BookId {
    pub id: i32,
}

#[derive(Selectable)]
#[diesel(table_name = books, check_for_backend(Sqlite))]
pub struct Book {
    #[diesel(embed)]
    pub identity: BookId,
    #[diesel(column_name = title)]
    pub display_title: String,
}

#[derive(FromSqlRow)]
pub struct Key(pub i32);

impl FromSql<Integer, Sqlite> for Key {
    fn from_sql(value: SqliteValue<'_, '_, '_>) -> deserialize::Result<Self> {
        <i32 as FromSql<Integer, Sqlite>>::from_sql(value).map(Self)
    }
}

#[derive(QueryId)]
pub struct StaticQuery;

#[derive(QueryId)]
pub struct Wrapper<T>(pub T);

#[derive(ValidGrouping)]
#[diesel(aggregate)]
pub struct Total;

fn valid_grouping<T: ValidGrouping<(), IsAggregate = is_aggregate::Yes>>() {}
fn has_query_id<T: QueryId<QueryId = Wrapper<StaticQuery>>>() {}
fn scalar_row<T: Queryable<Integer, Sqlite, Row = Key>>() {}
fn queryable<T: Queryable<(Integer, Text), Sqlite, Row = (i32, String)>>() {}
fn selectable<T: Selectable<Sqlite, SelectExpression = ((books::id,), books::title)>>() {}

const _: fn() = valid_grouping::<Total>;
const _: fn() = has_query_id::<Wrapper<StaticQuery>>;
const _: fn() = scalar_row::<Key>;
const _: fn() = queryable::<RawBook>;
const _: fn() = selectable::<Book>;

const _: fn(books::dsl::books) = |_| {};
const _: (books::id, books::title) = books::all_columns;

diesel::table! {
    authors {
        id -> Integer,
        display_name -> Text,
    }
}

diesel::table! {
    translations (text_id, locale) {
        text_id -> Integer,
        locale -> Text,
    }
}

diesel::allow_tables_to_appear_in_same_query!(authors, books, translations);

const _: fn(&authors::table) -> authors::id = <authors::table as diesel::Table>::primary_key;
const _: fn(&translations::table) -> (translations::text_id, translations::locale) =
    <translations::table as diesel::Table>::primary_key;

#[derive(QueryId)]
pub struct Join<L, R>(pub L, pub R);

#[derive(QueryId)]
pub struct Count<const N: usize>;

#[derive(diesel::DieselNumericOps)]
pub struct Price;

impl diesel::Expression for Price {
    type SqlType = Integer;
}
