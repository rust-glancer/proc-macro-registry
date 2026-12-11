#[byond_fn_impl::byond_fn]
pub fn add(a: u32, b: Option<u32>) -> u32 {
    a + b.unwrap_or_default()
}
