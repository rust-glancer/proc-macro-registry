use marker_blanket::marker_blanket;

#[marker_blanket]
pub trait Describe: core::fmt::Debug + Send {
    fn label(&self) -> &str {
        "object"
    }
}

pub fn check() -> impl Describe {
    7_u32
}

#[marker_blanket]
pub trait Persistent: 'static + core::fmt::Debug {}

pub fn persistent() -> impl Persistent {
    7_u32
}
