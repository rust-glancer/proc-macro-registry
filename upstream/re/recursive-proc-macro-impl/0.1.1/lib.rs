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

#[recursive]
pub fn walk<'a, T>(values: &'a [T], key: &T) -> Option<&'a T>
where
    T: PartialEq,
{
    let (first, rest) = values.split_first()?;
    if first == key {
        Some(first)
    } else {
        walk(rest, key)
    }
}
