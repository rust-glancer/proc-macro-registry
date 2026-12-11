pub trait FromTuple: Sized {
    from_tup_macro::tup_from_trait!();
}

impl<T> FromTuple for T {
    from_tup_macro::tup_from_impl!();
}

pub fn pair() -> [u64; 2] {
    u64::from_2((1_u8, 2_u16))
}
