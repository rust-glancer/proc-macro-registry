use dst_container_derive::{MaybeUninitProject, UnsizedClone};

#[repr(C)]
#[derive(MaybeUninitProject, UnsizedClone)]
pub struct Record {
    pub code: u64,
    pub bytes: [u8],
}
