use core::marker::PhantomData;
use to_shmem::{SharedMemoryBuilder, ToShmem};
use to_shmem_derive::ToShmem as DeriveToShmem;

#[derive(DeriveToShmem)]
pub struct Node<T> {
    pub value: T,
}

#[derive(DeriveToShmem)]
#[shmem(no_bounds)]
pub enum Optional<T, U>
where
    T: Copy,
{
    Empty,
    Value(#[shmem(field_bound)] T, PhantomData<U>),
}

pub fn store(
    value: &Optional<u8, std::rc::Rc<()>>,
    builder: &mut SharedMemoryBuilder,
) -> to_shmem::Result<Optional<u8, std::rc::Rc<()>>> {
    value.to_shmem(builder)
}
