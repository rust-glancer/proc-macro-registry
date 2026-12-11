use rtlola_macros::{covers_functionality, mode_functionality, HirMode};

pub trait HirMode {}

pub struct Hir<M> {
    mode: M,
}

#[mode_functionality]
pub trait Inspect {
    fn lookup(&self, topic: u32) -> bool;
}

#[derive(HirMode)]
pub struct Mode;

impl Inspect for Mode {
    fn lookup(&self, topic: u32) -> bool {
        topic == 0
    }
}

#[covers_functionality(Inspect, inner)]
pub struct Wrapped {
    inner: Mode,
}

pub fn exercise() -> bool {
    Wrapped { inner: Mode }.lookup(0)
}
