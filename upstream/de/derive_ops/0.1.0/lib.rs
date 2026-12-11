use derive_ops::{
    AddAssignRef, AddRef, DivAssignRef, DivRef, MulAssignRef, MulRef, SubAssignRef, SubRef,
};

#[derive(
    AddRef, AddAssignRef, SubRef, SubAssignRef, MulRef, MulAssignRef, DivRef, DivAssignRef,
)]
pub struct Pair<T> {
    x: T,
    y: T,
}

pub fn checked_operations(mut pair: Pair<u32>, rhs: &Pair<u32>) -> Pair<u32> {
    pair += rhs;
    pair -= 1;
    (pair * rhs) / 2
}
