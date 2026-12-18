use datasize::DataSize;

#[derive(DataSize)]
pub struct Buffer {
    #[data_size(with = estimate)]
    pub values: Vec<u32>,
    #[data_size(skip)]
    pub marker: u32,
}

#[derive(DataSize)]
pub enum Entry {
    Data(#[data_size(skip)] Vec<u32>),
    #[data_size(skip)]
    Ignored(String),
}

fn estimate(values: &Vec<u32>) -> usize {
    values.capacity() * std::mem::size_of::<u32>()
}
