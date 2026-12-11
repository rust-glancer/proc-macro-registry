use typesafe_builders::prelude::Builder;

#[derive(Builder)]
pub struct Point {
    #[builder(constructor)]
    pub x: u8,
    pub y: u8,
    #[builder(optional)]
    pub z: Option<u8>,
}

pub fn build() -> Point {
    Point::builder(1).y(2).build()
}
