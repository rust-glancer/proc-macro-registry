#[derive(derive_cmp_ops::CmpOps)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

pub fn next(mut old: Point, step: Point) -> Point {
    old += step;
    -old
}
