use deriver::From;

#[derive(From)]
pub enum Input {
    Text(String),
    Count(Option<u32>),
    Address(Box<u64>),
    Empty,
    Named { value: bool },
}
