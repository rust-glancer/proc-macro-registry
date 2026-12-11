pub struct Errno(pub libc::c_int);

#[repr(u16)]
#[derive(rsmnl_derive::NlaType)]
pub enum Attribute {
    Empty,
    Payload,
    _MAX,
}
