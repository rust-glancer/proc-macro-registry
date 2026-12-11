use std::collections::HashMap;

#[derive(Default, step_p21::TableInit)]
pub struct Table {
    point: HashMap<u64, step_p21::as_holder!(Point)>,
}

#[derive(Debug, Clone, PartialEq, step_p21::Holder)]
#[holder(table = Table)]
#[holder(field = point)]
#[holder(generate_deserialize)]
pub struct Point {
    x: f64,
    y: f64,
}

pub fn lookup(table: &Table, id: u64) -> step_p21::error::Result<Point> {
    step_p21::tables::EntityTable::get_owned(table, id)
}

pub fn parse(input: &str) -> step_p21::error::Result<Table> {
    input.parse()
}
