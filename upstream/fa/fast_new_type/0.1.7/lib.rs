use fast_new_type::new_type;

#[new_type]
pub struct Label(pub u32, pub bool);

#[new_type]
pub struct Defaults {
    pub value: u64,
    pub slot: u8,
}

#[new_type(value)]
pub struct Explicit {
    pub value: u64,
    pub slot: u8,
}

pub fn target(explicit: &Explicit) -> &u64 {
    explicit.as_ref()
}
