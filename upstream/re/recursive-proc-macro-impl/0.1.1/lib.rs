use recursive::recursive;

#[recursive]
pub fn factorial(n: u64) -> u64 {
    if n == 0 {
        1
    } else {
        n * factorial(n - 1)
    }
}

#[recursive]
pub fn once<T>(value: T) -> impl Iterator<Item = T> {
    core::iter::once(value)
}
