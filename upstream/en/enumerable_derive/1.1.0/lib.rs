use enumerable::Enumerable;

#[derive(Clone, Copy, Enumerable)]
pub enum Color {
    Red,
    Blue,
}

#[derive(Clone, Copy, Enumerable)]
pub struct Unit;
