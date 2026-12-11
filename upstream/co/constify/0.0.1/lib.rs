use constify::constify;

#[constify]
pub fn add(#[constify] a: bool, #[constify] b: bool, c: bool) -> u32 {
    u32::from(a) + u32::from(b) + u32::from(c)
}

#[constify]
pub fn select<T: Clone>(value: T, #[constify] enabled: bool) -> Option<T> {
    if enabled { Some(value) } else { None }
}
