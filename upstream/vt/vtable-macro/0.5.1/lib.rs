use const_field_offset::FieldOffsets;
use vtable::{FieldOffset, vtable};

pub struct Active(pub bool);

#[vtable]
#[repr(C)]
pub struct StatusVTable {
    #[field_offset(Active)]
    active: usize,
}

#[derive(FieldOffsets)]
#[repr(C)]
pub struct State {
    active: Active,
}

impl Status for State {}

impl StatusConsts for State {
    const active: FieldOffset<Self, Active> = Self::FIELD_OFFSETS.active();
}

pub const TABLE: StatusVTable = StatusVTable::new::<State>();
