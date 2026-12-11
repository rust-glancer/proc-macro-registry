use stacksafe::stacksafe;

#[stacksafe]
pub fn depth(size: usize) -> usize {
    if size == 0 { 0 } else { 1 + depth(size - 1) }
}

use stacksafe as runtime;

#[stacksafe(crate = crate::runtime)]
pub fn values() -> impl Iterator<Item = u32> {
    [1, 2].into_iter()
}

#[stacksafe::stacksafe]
pub fn identity<T>(value: T) -> T {
    value
}
