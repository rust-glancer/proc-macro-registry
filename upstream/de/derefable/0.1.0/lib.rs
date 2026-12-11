use derefable::Derefable;

#[derive(Derefable)]
pub struct Shared {
    pub extra: bool,
    #[deref]
    inner: Vec<u8>,
}

#[derive(Derefable)]
pub struct Mutable(pub bool, #[deref(mutable)] Vec<u8>);

pub fn values(shared: Shared, mut mutable: Mutable) -> usize {
    mutable.push(1);
    shared.len() + mutable.len()
}
