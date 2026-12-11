use ribbit::{Pack, Unpack};

#[derive(Copy, Clone, Pack)]
#[ribbit(size = 16)]
pub struct Flags {
    pub high: u8,
    pub low: u8,
}

#[derive(Copy, Clone, Pack)]
#[ribbit(size = 8, packed(rename = "Wire"))]
pub enum Code {
    One,
    Two,
}

pub fn round_trip(flags: Flags, code: Code) -> (Flags, Code) {
    let packed: FlagsPacked = flags.pack();
    let wire: Wire = code.pack();
    (packed.unpack(), wire.unpack())
}
