use bitfields::{bitfield, bitflag};

const INIT: u8 = 2;

#[bitfield(u8)]
pub struct Register {
    #[bits(2, access = RO)]
    pub kind: u8,
    #[bits(6, access = WO, default = INIT)]
    pub count: u8,
}

#[bitfield(u8, new = false, from_into_bits = false, builder = false, copy = false)]
pub struct Record {
    #[bits(access = rw)]
    pub value: u8,
    #[bits(ignore = true)]
    pub metadata: String,
}

#[bitflag(u8)]
pub enum Kind {
    #[base]
    Other = 0,
    Known = 1,
}

#[bitflag]
#[repr(u16)]
pub enum WideKind {
    #[default]
    Other = 0,
    Known = 1,
}

pub fn signatures() -> Result<(u8, u16), &'static str> {
    let mut register = RegisterBuilder::new().checked_with_count(7)?.build();
    register.checked_set_count(12)?;
    let record = Record::default();
    Ok((
        register.kind() + record.value() + Kind::Known.into_bits(),
        WideKind::from_bits(1).into_bits(),
    ))
}

mod registers {
    #[bitfields::bitfield(u8)]
    pub struct Access {
        #[bits(access = ro)]
        value: u8,
    }
}

pub fn read_inherited_visibility(access: registers::Access) -> u8 {
    access.value()
}
