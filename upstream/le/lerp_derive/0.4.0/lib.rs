use lerp::Lerp;

type Coordinate = f64;

#[derive(Clone, Copy, Lerp)]
pub struct Point {
    pub x: f32,
    #[lerp(f64)]
    pub y: Coordinate,
    #[lerp(skip)]
    pub label: &'static str,
}

#[derive(Clone, Copy, Lerp)]
pub struct TuplePoint(f32, #[lerp(f64)] f64, #[lerp(skip)] &'static str);

pub fn midpoint(left: TuplePoint, right: TuplePoint) -> TuplePoint {
    left.lerp(right, 0.5f32)
}
