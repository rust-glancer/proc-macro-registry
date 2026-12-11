#[derive(flag_mast::Flags)]
#[flag(name = "read", value = 1)]
#[flag(name = "write", value = 2)]
pub struct Access {
    #[flag_backing_field]
    pub bits: u32,
}
