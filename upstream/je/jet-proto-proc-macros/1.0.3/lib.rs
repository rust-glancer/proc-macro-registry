use jet_proto_proc_macros::assert_size;

#[assert_size(16, aligns)]
#[repr(C)]
pub struct Record {
    pub a: u64,
    pub b: u64,
}

#[assert_size("8")]
#[repr(u64)]
pub enum Mark {
    One,
}
