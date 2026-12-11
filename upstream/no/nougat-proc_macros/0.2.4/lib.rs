use nougat::{gat, Gat};

#[gat]
pub trait Family {
    type Borrowed<'a>
    where
        Self: 'a;
}

pub struct Stored;

#[gat]
impl Family for Stored {
    type Borrowed<'a> = &'a u8;
}

pub type StoredBorrow<'a> = Gat!(<Stored as Family>::Borrowed<'a>);
