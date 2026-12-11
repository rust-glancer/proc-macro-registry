use const_fn_specialization::const_fn_specialization;

#[const_fn_specialization]
pub const fn twice(value: u32) -> u32 {
    value * 2
}

#[const_fn_specialization]
pub fn twice(value: u32) -> u32 {
    value * 2
}
