use diesel::expression::AsExpression;
use diesel_derive_enum::DbEnum;

#[derive(DbEnum)]
#[DbValueStyle = "verbatim"]
pub enum OrderStatus {
    #[db_rename = "waiting"]
    Pending,
    Complete,
}

pub fn status_expression(
    status: OrderStatus,
) -> impl diesel::Expression<SqlType = OrderStatusMapping> {
    AsExpression::<OrderStatusMapping>::as_expression(status)
}
