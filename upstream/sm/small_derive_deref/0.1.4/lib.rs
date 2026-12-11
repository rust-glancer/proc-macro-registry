use small_derive_deref::{Deref, DerefMut};

#[derive(Deref, DerefMut)]
pub struct Split<T: Copy> {
    #[DerefTarget]
    pub read: T,
    #[DerefMutTarget]
    pub write: T,
}

#[derive(Deref, DerefMut)]
pub struct Pair(pub u32, pub String);

pub fn replace(pair: &mut Pair, value: u32) {
    **pair = value;
}
