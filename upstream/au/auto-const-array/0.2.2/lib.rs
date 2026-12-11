auto_const_array::auto_const_array! {
    pub const VALUES: [u8; _] = [1, 1 + 1, 3];
    pub const FLAGS: [bool; _] = [true];
}

#[auto_const_array::auto_const_array_attr]
pub const CONDITIONAL: [u8; _] = [
    1,
    #[cfg(unix)]
    2,
];
