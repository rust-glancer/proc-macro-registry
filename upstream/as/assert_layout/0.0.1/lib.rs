#[assert_layout::assert_layout(size = 5)]
#[repr(C, packed)]
pub struct Packet {
    #[assert_layout(size = 1, offset = 0)]
    pub code: u8,
    #[assert_layout(offset = 1)]
    pub value: u32,
}
