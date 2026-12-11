use volatile::{
    access::{ReadOnly, ReadWrite, WriteOnly},
    VolatileFieldAccess, VolatilePtr,
};

#[repr(C)]
#[derive(VolatileFieldAccess)]
pub struct Registers {
    pub device: u32,
    #[access(ReadOnly)]
    pub status: u16,
    #[access(WriteOnly)]
    pub reset: u8,
}

pub fn fields(
    registers: VolatilePtr<'_, Registers>,
) -> (
    VolatilePtr<'_, u32, ReadWrite>,
    VolatilePtr<'_, u16, ReadOnly>,
    VolatilePtr<'_, u8, WriteOnly>,
) {
    (registers.device(), registers.status(), registers.reset())
}
