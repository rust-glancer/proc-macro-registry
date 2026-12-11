use human_units::{iec::iec_unit, si::si_unit};

#[si_unit(symbol = "W")]
pub struct Watts(u32);

#[iec_unit(symbol = "B", min_prefix = "Ki", max_prefix = "gibi")]
pub struct Size(u64);

pub const POWER: Watts = Watts::from_si(1);
pub const CAPACITY: Size = Size::with_iec_prefix(1, human_units::iec::Prefix::Kibi);
