use diesel::{
    deserialize::{self, FromSql, FromSqlRow, Queryable, QueryableByName},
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

#[derive(diesel::sql_types::DieselNumericOps)]
pub struct Price;

impl diesel::Expression for Price {
    type SqlType = Integer;
}

#[derive(QueryId)]
pub struct Mixed<'a, T: Sized, const N: usize, U = StaticQuery>(&'a T, [U; N])
where
    T: 'a;

fn mixed_query<T: QueryId<QueryId = Mixed<'static, StaticQuery, 3, StaticQuery>>>() {}
const _: fn() = mixed_query::<Mixed<'static, StaticQuery, 3>>;

#[derive(Queryable)]
pub struct Wide<T: Clone>(pub i32, pub i32, pub i32, pub i32, pub i32, pub i32, pub T)
where
    T: Send;

#[derive(diesel::sql_types::DieselNumericOps)]
pub struct Amount<T: Copy>(pub T);
impl<T: Copy> diesel::Expression for Amount<T> {
    type SqlType = Integer;
}

#[derive(Debug, Clone, Copy, QueryId, diesel::sql_types::SqlType)]
#[diesel(sqlite_type(name = "Text"))]
pub struct Label;

#[derive(Debug, diesel::expression::AsExpression)]
#[diesel(sql_type = Integer)]
pub struct BookKey(i32);

impl diesel::serialize::ToSql<Integer, Sqlite> for BookKey {
    fn to_sql<'b>(
        &'b self,
        out: &mut diesel::serialize::Output<'b, '_, Sqlite>,
    ) -> diesel::serialize::Result {
        out.set_value(self.0);
        Ok(diesel::serialize::IsNull::No)
    }
}

fn as_nullable<T: diesel::expression::AsExpression<diesel::sql_types::Nullable<Integer>>>() {}
const _: fn() = as_nullable::<BookKey>;
const _: fn() = as_nullable::<&&BookKey>;

diesel::table! {
    use diesel::sql_types::*;
    use super::Label;
    #[sql_name = "User"]
    tenant.users {
        #[sql_name = "Name"]
        #[max_length = 32]
        name -> Text,
        id -> Integer,
        code -> Label,
    }
}

diesel::view! {
    titles {
        title -> Text,
        copies -> BigInt,
    }
}

const _: fn(&users::table) -> users::id = <users::table as diesel::Table>::primary_key;
const _: (titles::title, titles::copies) = titles::all_columns;
const _: fn(titles::dsl::titles) = |_| {};

#[derive(diesel::Identifiable, QueryableByName)]
#[diesel(table_name = books)]
pub struct BookRecord {
    #[diesel(column_name = id)]
    pub key: i32,
    #[diesel(column_name = title, deserialize_as = String)]
    pub label: Box<str>,
}

#[derive(QueryableByName)]
pub struct BookCount {
    #[diesel(embed)]
    pub record: BookRecord,
    #[diesel(sql_type = diesel::sql_types::BigInt)]
    pub total: i64,
}

pub fn record_id(book: &BookRecord) -> &i32 {
    diesel::Identifiable::id(book)
}

#[derive(diesel::Insertable)]
#[diesel(table_name = books)]
pub struct Draft<'a> {
    #[diesel(column_name = title)]
    pub name: Option<&'a str>,
    #[diesel(skip_insertion)]
    pub scratch: Vec<i32>,
}

#[derive(diesel::Insertable)]
#[diesel(table_name = books, treat_none_as_default_value = false)]
pub struct OwnedDraft {
    #[diesel(serialize_as = String)]
    pub title: Box<str>,
}

fn insert<T: diesel::Insertable<books::table>>() {}
const _: fn() = insert::<Draft<'static>>;
const _: fn() = insert::<&Draft<'static>>;
const _: fn() = insert::<OwnedDraft>;

diesel::define_sql_function! {
    #[sql_name = "LOWER"]
    fn lower_text(value: Text) -> Text;
}

#[diesel::declare_sql_function]
extern "SQL" {
    #[sql_name = "LENGTH"]
    fn string_size(value: Text) -> Integer;
    fn add_values(left: Integer, right: Integer) -> Integer;
}

fn sql_expressions() {
    fn expression<ST, E: diesel::expression::Expression<SqlType = ST>>(_: E) {}
    expression::<Text, _>(lower_text(books::title));
    expression::<Integer, _>(string_size(books::title));
    expression::<Integer, _>(add_values(books::id, 1));
}

#[derive(Debug, diesel::types::Enum)]
#[diesel(sql_type = Text, rename_all = "snake_case")]
pub enum State {
    InProgress,
    #[diesel(rename = "done")]
    Closed,
}

fn text_value<T: FromSql<Text, Sqlite> + diesel::expression::AsExpression<Text>>() {}
const _: fn() = text_value::<State>;

#[derive(diesel::HasQuery)]
#[diesel(table_name = books)]
pub struct Title {
    pub title: String,
}

fn title_query() {
    let _ = <Title as diesel::HasQuery<Sqlite>>::base_query();
}

#[derive(diesel::query_builder::AsChangeset)]
#[diesel(table_name = books)]
pub struct EditBook<'a> {
    pub id: i32,
    #[diesel(column_name = title)]
    pub name: Option<&'a str>,
    #[diesel(skip_update)]
    pub scratch: Vec<String>,
}

fn change<T: diesel::query_builder::AsChangeset<Target = books::table>>() {}
const _: fn() = change::<EditBook<'static>>;
const _: fn() = change::<&EditBook<'static>>;

#[derive(diesel::associations::Associations)]
#[diesel(table_name = translations)]
#[diesel(belongs_to(BookRecord, foreign_key = text_id))]
pub struct Translation {
    pub text_id: i32,
    pub locale: String,
}

fn translated<
    T: diesel::associations::BelongsTo<BookRecord, ForeignKeyColumn = translations::text_id>,
>() {
}
const _: fn() = translated::<Translation>;

#[derive(diesel::Insertable, diesel::query_builder::AsChangeset)]
#[diesel(table_name = books)]
pub struct OptionalTitle {
    pub title: ::std::option::Option<String,>,
}

const _: fn() = insert::<OptionalTitle>;
const _: fn() = insert::<&OptionalTitle>;
const _: fn() = change::<OptionalTitle>;
const _: fn() = change::<&OptionalTitle>;
