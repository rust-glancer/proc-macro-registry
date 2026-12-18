use loupe::MemoryUsage;

#[derive(MemoryUsage)]
pub struct Report<T: MemoryUsage> {
    pub parsed: T,
    #[loupe(skip)]
    pub cache: Vec<u64>,
}

#[derive(MemoryUsage)]
pub enum Level {
    Empty,
    Value(usize),
}

pub fn measure<T: MemoryUsage>(report: &Report<T>) -> usize {
    loupe::size_of_val(report)
}
