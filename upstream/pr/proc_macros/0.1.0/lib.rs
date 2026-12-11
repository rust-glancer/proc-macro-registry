#[derive(proc_macros::From)]
pub struct Reading {
    pub code: u16,
    pub source: Option<String>,
}

pub fn new_reading(code: u16, source: Option<String>) -> Reading {
    Reading::from(code, source)
}
