use ruststep::{as_holder, Deserialize, Holder, TableInit};
use std::collections::HashMap;

#[derive(TableInit, Default)]
pub struct Tables {
    points: HashMap<u64, as_holder!(Point)>,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Holder)]
#[holder(table = Tables)]
#[holder(field = points)]
#[holder(generate_deserialize)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}
