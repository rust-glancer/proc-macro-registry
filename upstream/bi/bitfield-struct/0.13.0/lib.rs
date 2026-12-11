use bitfield_struct::{bitenum, bitfield};

#[bitfield(u8)]
pub struct Register {
    #[bits(3, access = RO)]
    pub tag: u8,
    #[bits(4, access = WO)]
    pub value: u8,
    #[bits(1)]
    _reserved: bool,
}

pub fn value(bits: u8, value: u8) -> Result<(u8, u8), ()> {
    let register = Register::from_bits(bits).with_value_checked(value)?;
    Ok((register.tag(), register.value()))
}

#[bitfield(u8, new = false, conversion = false)]
pub struct NoBits {
    #[bits(access = None)]
    value: u8,
}

pub fn trait_conversions(value: u8) -> u8 {
    u8::from(NoBits::from(value))
}

#[bitenum(all = true, into = false)]
#[repr(u8)]
pub enum Kind {
    #[fallback]
    Default = 0,
    Active = 1,
}

pub const VALUES: [Kind; 2] = Kind::all();
pub const FALLBACK: Kind = Kind::from_bits(99);

#[cfg(feature = "check-negative")]
pub fn modify_tag(mut value: Register) {
    value.set_tag(3); // expected-error E0599
}

#[derive(Clone, Copy)]
pub struct Byte(pub u8);

impl Byte {
    const fn new(value: u8) -> Self {
        Self(value)
    }

    const fn value(self) -> u8 {
        self.0
    }
}

const INITIAL: u8 = 2;

#[bitfield(u8, repr = Byte, from = Byte::new, into = Byte::value)]
pub struct Custom {
    #[bits(access = RW, default = INITIAL)]
    pub value: u8,
}

pub fn custom_bits(value: u8) -> Byte {
    Custom::new().with_value(value).into_bits()
}

#[bitfield(u8, debug = false, hash = true)]
pub struct Hashed {
    pub value: u8,
}

fn debug_trait<T: core::fmt::Debug>() {}
fn hash_trait<T: core::hash::Hash>() {}

const _: fn() = debug_trait::<Register>;
const _: fn() = hash_trait::<Hashed>;
