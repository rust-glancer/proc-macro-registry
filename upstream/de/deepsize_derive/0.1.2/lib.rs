use deepsize::DeepSizeOf;

#[derive(DeepSizeOf)]
pub struct Record {
    pub items: Vec<String>,
}

#[derive(DeepSizeOf)]
pub enum Element<T: Clone>
where
    T: Send,
{
    Value(T),
    Empty,
}

pub fn estimate(record: &Record, item: &Element<String>) -> (usize, usize) {
    (record.deep_size_of(), item.deep_size_of())
}
