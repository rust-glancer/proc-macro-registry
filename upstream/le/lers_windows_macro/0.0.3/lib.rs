pub const READ: u32 = 1;
pub const WRITE: u32 = 2;

#[derive(lers_windows_macro::FromInto)]
pub struct Mode(pub u32);

#[lers_windows_macro::self_attr(READ, WRITE)]
impl Mode {}
