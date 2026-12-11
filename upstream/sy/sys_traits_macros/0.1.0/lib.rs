pub mod io {
    pub trait Read {}
}

pub trait Write {}

#[sys_traits::auto_impl]
pub trait ReadWrite: crate::io::Read + Write {
    fn flush(&self) {}
}

#[sys_traits_macros::auto_impl]
pub trait Readable: io::Read {}

pub struct Device;

impl io::Read for Device {}
impl Write for Device {}

pub fn device() -> impl ReadWrite + Readable {
    Device
}
