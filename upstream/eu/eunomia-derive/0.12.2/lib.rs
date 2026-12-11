use eunomia::{Pod, Zeroable};

#[repr(C)]
#[derive(Zeroable)]
pub struct Pair<T>(T, u32)
where
    T: Copy;

#[repr(C)]
#[derive(Clone, Copy, Zeroable, Pod)]
pub struct Point {
    x: u32,
    y: u32,
}

pub mod wire {
    pub use eunomia::{Pod, Zeroable};
}

#[repr(transparent)]
#[derive(Clone, Copy, wire::Zeroable, wire::Pod)]
#[eunomia(crate_path = crate::wire)]
pub struct Word<T>(T);

fn require_pod<T: Pod>() {}
fn require_zeroable<T: Zeroable>() {}

pub fn signatures() {
    require_pod::<Point>();
    require_pod::<Word<u32>>();
    require_zeroable::<Pair<u8>>();
}
