use get_size2::GetSize;

#[derive(GetSize)]
pub struct Stats {
    #[get_size(size = 80)]
    pub metadata: String,
    #[get_size(size_fn(measure))]
    pub data: Vec<u8>,
    #[get_size(ignore)]
    pub marker: usize,
}

fn measure(data: &Vec<u8>) -> usize {
    data.capacity()
}

pub fn bytes(value: &Stats) -> usize {
    value.get_heap_size()
}

#[derive(GetSize)]
pub struct Wrapper<T>(pub T)
where
    T: Clone;

pub fn wrapped_bytes<T: GetSize + Clone>(value: &Wrapper<T>) -> usize {
    value.get_heap_size()
}
