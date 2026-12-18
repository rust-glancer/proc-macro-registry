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

pub fn write_order(out: &mut dyn std::fmt::Write) {
    OrderItem.unquoted(out);
}

use sea_query as sql;

#[enum_def(prefix = "Db", suffix = "", crate_name = "sql")]
pub struct Invoice {
    pub due_at: i64,
}

#[test]
fn identifiers_write_the_column_name() {
    let mut out = String::new();
    OrderColumns::ShipmentId.unquoted(&mut out);
    assert_eq!(out, "shipment_id");
    assert_eq!(DbInvoice::DueAt.as_str(), "due_at");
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
