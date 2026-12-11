use deepsize2::DeepSizeOf;

#[derive(DeepSizeOf)]
pub struct Entry<T: Clone>
where
    T: Send,
{
    pub value: T,
    pub name: String,
}

#[derive(DeepSizeOf)]
pub enum Either {
    Owned(String),
    Empty,
}

pub fn size(value: &Entry<u32>, alternative: &Either) -> usize {
    value.deep_size_of() + alternative.deep_size_of()
}

#[derive(deepsize2::DeepSizeOf)]
pub enum Item<T> {
    One(T),
    Named { value: T },
    Empty,
}

#[derive(deepsize2::DeepSizeOf)]
pub struct Wrapper(pub String);
