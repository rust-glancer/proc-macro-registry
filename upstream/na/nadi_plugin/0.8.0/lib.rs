use nadi_core::attrs::Attribute;
use nadi_plugin::{FromAttribute, FromAttributeRelaxed};

#[derive(FromAttribute, FromAttributeRelaxed)]
pub struct Coordinate {
    pub x: i64,
    pub y: f64,
}
