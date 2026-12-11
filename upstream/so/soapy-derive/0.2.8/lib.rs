#[derive(soapy::Soapy)]
pub struct Point {
    pub x: i64,
    pub label: String,
}

pub fn labels(points: &soapy::Soa<Point>) -> &[String] {
    points.label()
}
