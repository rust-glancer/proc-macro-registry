use serialr::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct Frame {
    count: u8,
}

#[derive(Serialize, Deserialize)]
pub enum Command {
    Stop,
    Start(u8),
}

#[derive(Serialize, Deserialize)]
pub enum Generic<T>
where
    T: Copy,
{
    Empty,
    Value(T),
}
