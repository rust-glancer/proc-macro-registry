use sea_query::{Iden as SqlName, IdenStatic, enum_def};

#[derive(SqlName)]
#[iden = "order-item"]
pub struct OrderItem;

#[derive(IdenStatic)]
pub enum Column {
    #[iden(rename = "item_label")]
    Label,
}

#[enum_def(table_name = "orders", suffix = "Columns")]
pub struct Order {
    pub id: i32,
}

pub fn sql_name() -> &'static str {
    OrderColumns::Table.as_str()
}

pub fn label() -> &'static str {
    Column::Label.as_str()
}

pub fn raw_value(value: i32) -> (String, sea_query::Values) {
    sea_query::raw_query!(PostgresQueryBuilder, "SELECT {value}").into_parts()
}
