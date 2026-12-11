use unimpl::unimpl;

#[unimpl]
#[must_use]
pub fn next(index: usize) -> u32;

#[unimpl]
pub async fn load<T>(value: T) -> T
where
    T: Clone;
