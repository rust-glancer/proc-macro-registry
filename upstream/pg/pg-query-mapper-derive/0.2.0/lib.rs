use pg_query_mapper_derive::{PgQueryMapper, UpdateShape};

#[derive(PgQueryMapper)]
pub struct User {
    #[pg_mapper(column = "user_name")]
    pub name: String,
    pub id: i64,
    #[pg_mapper(skip)]
    pub cached: bool,
}

#[derive(UpdateShape)]
pub struct Patch {
    #[pg_mapper(column = "user_name")]
    pub name: Option<String>,
    pub status: pg_query_builder::Field<Option<bool>>,
    #[pg_mapper(skip_update)]
    pub cached: bool,
}

pub fn row_mapper(
    columns: &[tokio_postgres::Column],
) -> Result<UserMapper, pg_query_mapper::MapperError> {
    UserMapper::new(columns)
}

pub const COLUMN_NAME: &str = User::C.name;
