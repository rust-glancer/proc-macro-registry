use pgbatis::{pgmacro::PGCRUD, ColumnExt, Parameters, Row, ToSql};

#[derive(PGCRUD)]
pub struct UserRecord {
    pub name: Option<String>,
    pub age: Option<i32>,
}

pub fn select_shape() -> (String, &'static str) {
    (UserRecord::get_field_list(), UserRecordColumn::Name.get())
}
