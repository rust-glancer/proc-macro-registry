pub const INDICES: [usize; 4] = car::from_fn!(|i: usize| i * 2);
pub const CONSTANT: [u8; 2] = car::from_fn!(|| 7);
pub const MAPPED: [usize; 4] = car::map!(INDICES, |value: usize, i: usize| value + i);
pub const OPTIONAL: Option<[usize; 4]> = car::try_from_fn_option!(|i: usize| i.checked_add(1));

pub fn result() -> Result<[u8; 3], std::num::TryFromIntError> {
    car::try_from_fn_result!(|i: usize| i.try_into())
}
