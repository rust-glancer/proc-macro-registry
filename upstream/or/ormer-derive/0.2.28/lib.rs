use ormer_derive::{DbValue, FieldType, ModelEnum, raw};

#[derive(Debug, Clone, DbValue)]
#[db_type(sqlite = "TEXT")]
pub struct Identifier(pub String);

#[derive(Debug, Clone, FieldType)]
pub struct Label(pub String);

#[derive(Debug, Clone, ModelEnum)]
pub enum Status {
    Active,
    Paused,
}

pub fn timestamp() -> ormer::RawExpr<()> {
    raw!("CURRENT_TIMESTAMP")
}
