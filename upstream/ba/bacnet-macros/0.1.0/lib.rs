use bacnet_macros::remove_lifetimes_from_fn_args;

#[remove_lifetimes_from_fn_args]
pub fn read<'a>(left: &'a u32, right: &'a &'a u32) -> u32 {
    *left + **right
}

#[remove_lifetimes_from_fn_args]
#[inline]
pub fn bump<'a>(value: &'a mut u32) {
    *value += 1;
}
