#[derive(uniform_array_derive::UniformArray)]
pub struct Pair {
    pub left: u32,
    pub right: u32,
}

#[derive(uniform_array_derive::UniformArray)]
pub struct Empty;

pub fn update(pair: &mut Pair, index: usize) -> usize {
    pair[index] += 1;
    pair.len()
}

#[derive(uniform_array_derive::UniformArray)]
pub struct Wrapped<T>(pub T)
where
    T: Copy;

pub fn replace<T: Copy>(value: &mut Wrapped<T>, replacement: T) -> T {
    let old = value[0];
    value[0] = replacement;
    old
}
