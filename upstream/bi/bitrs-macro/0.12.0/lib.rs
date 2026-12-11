use bitrs::{bitfield_repr, layout, multilayout};

#[bitfield_repr(u8)]
pub enum Mode {
    Off = 0,
    Active = 1,
}

layout!({
    pub struct Status(u16);
    {
        let mode @ 15..12: Mode = Mode::Active;
        let ready @ 0;
    }
});

multilayout!({
    #[bitrs(rv32)]
    pub struct Status32(u32);
    #[bitrs(rv64)]
    pub struct Status64(u64);
    {}
    #[rv32]
    {
        let mode @ 15..12;
    }
    #[rv64]
    {
        let mode @ 31..28;
    }
});

pub fn mode(status: &Status) -> Mode {
    status.mode()
}
