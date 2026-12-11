use nstdapi::nstdapi;

#[nstdapi]
pub struct Entry<T: Copy> {
    pub value: T,
}

#[nstdapi]
pub enum Mode {
    Idle,
    Run,
}

#[nstdapi]
pub union Value {
    pub a: u32,
    pub b: f32,
}
