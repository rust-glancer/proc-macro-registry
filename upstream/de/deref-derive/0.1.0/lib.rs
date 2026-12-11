use deref_derive::{Deref, DerefMut};

#[derive(Deref, DerefMut)]
pub struct Data(pub bool, #[deref] pub Vec<u32>);

#[derive(Deref)]
pub struct Borrow<'a> {
    pub inner: &'a str,
}

pub fn append(data: &mut Data, value: u32) {
    data.push(value);
}
