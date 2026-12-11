use rustorm::{FromDao, ToColumnNames, ToDao, ToTableName};

#[derive(FromDao, ToColumnNames, ToDao, ToTableName)]
pub struct StockItem {
    stock_id: i32,
    sku: String,
}

pub fn convert(item: StockItem) -> rustorm_dao::Dao {
    rustorm_dao::ToDao::to_dao(&item)
}
