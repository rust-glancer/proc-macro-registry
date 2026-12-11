#[derive(Clone, Copy, buffering::NoCopy)]
#[repr(C)]
#[nocopy_macro(endian = "big")]
pub struct Header {
    pub length: u16,
    pub flags: u8,
}

#[derive(Clone, Copy, buffering::NoCopy)]
#[repr(C)]
#[nocopy_macro(name = "WireCode", endian = "little")]
pub struct Code {
    pub value: u32,
}
