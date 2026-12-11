use rorm::{DbEnum, FieldType};

#[derive(DbEnum)]
pub enum Status {
    Pending,
    Enabled,
}

#[derive(FieldType)]
#[rorm(experimental)]
pub struct Metrics {
    pub ok: bool,
    pub count: i64,
}
