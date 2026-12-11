use iter_tuple::{struct_derive, tuple_derive, tuple_sqlite3};
use polars_core::prelude::{AnyValue, DataType};

macro_rules! to_any {
    ($value:expr, DataType::UInt64) => {
        AnyValue::UInt64($value)
    };
    ($value:expr, DataType::String) => {
        AnyValue::String($value)
    };
}

macro_rules! from_any {
    ($value:expr, DataType::UInt64) => {
        match $value {
            AnyValue::UInt64(value) => value,
            _ => 0,
        }
    };
    ($value:expr, DataType::String) => {
        match $value {
            AnyValue::String(value) => value,
            _ => "",
        }
    };
}

pub trait IntoAnyValueVec<'a> {
    fn into_vec(self) -> Vec<AnyValue<'a>>;
}

pub trait ToSqlite3ValueVec {
    fn to_sqlite3_vec(&self) -> Vec<(&str, sqlite::Value)>;
}

#[struct_derive((id, text), (UInt64, String))]
#[tuple_sqlite3(UInt64, String)]
#[tuple_derive(UInt64, String)]
pub type Record<'a> = (u64, &'a str);

pub fn read_row(row: &sqlite::Row) -> StRecord<'_> {
    row.into()
}

pub fn values(record: Record<'_>) -> Vec<AnyValue<'_>> {
    RecRecord::into_iter(record).collect()
}
