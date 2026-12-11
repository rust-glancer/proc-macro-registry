use tosql::{ToSql, ToSqlTrait};

#[derive(ToSql)]
pub struct Row {
    pub id: u32,
    pub enabled: bool,
    pub title: String,
    pub digest: [u8; 32],
}

pub fn dump(row: &Row) -> tosql::Bytes {
    row.dump()
}
