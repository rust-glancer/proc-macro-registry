use generic_parameterize::parameterize;

#[parameterize(T = (u8, u32))]
fn size<T>() -> usize {
    core::mem::size_of::<T>()
}

#[parameterize(S = (i32,), M = [1, 2, 4], fmt = "{fn}_{M}x{M}")]
fn dimension<S, const M: usize>() -> usize
where
    S: Copy,
{
    M
}

pub fn registries() -> (&'static [fn() -> usize], &'static [fn() -> usize]) {
    (&size::manifest, &dimension::manifest)
}
