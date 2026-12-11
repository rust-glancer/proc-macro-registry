use size_of::SizeOf;

#[derive(SizeOf)]
pub struct Sample<T> {
    pub data: Vec<T>,
    #[size_of(skip)]
    pub marker: *const u8,
}

#[derive(SizeOf)]
pub enum Entry<T> {
    Empty,
    Item { value: T },
    Wrapped(T),
    Handle(#[size_of(skip)] *const u8),
}

#[derive(SizeOf)]
#[size_of(skip_all)]
pub struct Foreign<T>(pub T);
