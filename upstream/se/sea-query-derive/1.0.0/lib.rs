use sea_query::{Iden as SqlName, IdenStatic, enum_def};

#[derive(SqlName)]
#[iden = "order-item"]
pub struct OrderItem;

#[derive(Clone, Copy, IdenStatic)]
pub enum Column {
    #[iden(rename = "item_label")]
    Label,
}

#[enum_def(table_name = "orders", suffix = "Columns")]
pub struct Order {
    pub id: i32,
    pub shipment_id: u64,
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

use sea_query as sql;

#[enum_def(prefix = "Db", suffix = "", crate_name = "sql")]
pub struct Invoice {
    pub due_at: i64,
}

#[enum_def]
pub struct Account {
    pub user_id: u64,
}

#[test]
fn column_identifiers_preserve_sql_names() {
    assert_eq!(OrderColumns::Table.as_str(), "orders");
    assert_eq!(OrderColumns::ShipmentId.as_str(), "shipment_id");
    assert_eq!(DbInvoice::DueAt.as_str(), "due_at");
    assert_eq!(AccountIden::UserId.as_ref(), "user_id");
}

#[enum_def]
pub struct Events {
    pub id: u32,
    pub r#type: String,
    pub r#match: bool,
}

pub fn raw_columns() -> (EventsIden, EventsIden) {
    (EventsIden::RType, EventsIden::RMatch)
}
