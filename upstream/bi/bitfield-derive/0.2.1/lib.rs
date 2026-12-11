use bitfield_derive::BitFields;

#[derive(BitFields, Default)]
pub struct ErrorFlags {
    #[bitfield(code @ "7:4" as u8 "Error code")]
    #[bitfield(read, _ @ "8" as bool)]
    #[bitfield(_, write @ "9" as bool)]
    pub value: u16,
}

pub fn flags() -> (u8, bool) {
    let mut flags = ErrorFlags::default();
    flags.set_code(2);
    flags.write(true);
    (flags.code(), flags.read())
}
