use soavec::{SoAVec, SoAble};

#[derive(SoAble)]
pub struct Point {
    pub x: u32,
    pub label: String,
}

pub fn view(points: &SoAVec<Point>) -> PointSlice<'_> {
    points.as_slice()
}

pub fn mutate(points: &mut SoAVec<Point>) -> PointSliceMut<'_> {
    points.as_mut_slice()
}
