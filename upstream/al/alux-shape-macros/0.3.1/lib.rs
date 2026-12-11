use alux_shape_macros::Shape;

#[derive(Shape)]
pub struct Point {
    pub code: u32,
    pub enabled: bool,
}
