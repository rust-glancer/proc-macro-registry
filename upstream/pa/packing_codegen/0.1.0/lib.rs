#[derive(packing::Packed)]
#[packed(little_endian, lsb0)]
pub struct Header {
    #[pkd(7, 0, 0, 2)]
    pub signature: [u8; 3],
    #[pkd(7, 0, 3, 4)]
    pub count: u16,
}
