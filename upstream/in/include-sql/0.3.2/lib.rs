use include_sqlite_sql::{impl_sql, include_sql, index_of};

include_sql!("/statements.sql");

pub const ID_INDEX: usize = index_of!(id in [name, flag, id] + 1);
