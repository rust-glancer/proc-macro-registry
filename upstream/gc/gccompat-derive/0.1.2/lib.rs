use gccompat_derive::GcCompat;
use libspecr::hidden::GcCompat;

#[derive(GcCompat)]
pub struct Pair<T: Copy> {
    pub first: T,
    pub tail: usize,
}

#[derive(GcCompat)]
pub enum Entry {
    Empty,
    Pair(usize, usize),
    Label { label: usize },
}

pub fn visit<T: libspecr::hidden::GcCompat>(value: &T) -> std::collections::HashSet<usize> {
    let mut points = std::collections::HashSet::new();
    value.points_to(&mut points);
    points
}
