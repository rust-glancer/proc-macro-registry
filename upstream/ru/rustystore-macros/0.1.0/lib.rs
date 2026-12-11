use rustystore_macros::Storing;

pub trait Storing {}

#[derive(Storing)]
pub struct Record(pub u32);

#[derive(Storing)]
pub enum Entry {
    Present,
    Missing,
}
