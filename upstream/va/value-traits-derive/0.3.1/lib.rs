use value_traits::{
    Iterators, IteratorsMut, Subslices, SubslicesMut,
    iter::IterateByValue,
    slices::{SliceByValue, SliceByValueMut, SliceByValueSubslice, SliceByValueSubsliceMut},
};

#[derive(Subslices, SubslicesMut, Iterators, IteratorsMut)]
pub struct Bytes(Vec<u8>);

impl SliceByValue for Bytes {
    type Value = u8;

    fn len(&self) -> usize {
        self.0.len()
    }

    unsafe fn get_value_unchecked(&self, index: usize) -> Self::Value {
        self.0[index]
    }
}

impl SliceByValueMut for Bytes {
    unsafe fn set_value_unchecked(&mut self, index: usize, value: Self::Value) {
        self.0[index] = value;
    }

    type ChunksMut<'a> = std::slice::ChunksMut<'a, u8>;
    type ChunksMutError = std::convert::Infallible;

    fn try_chunks_mut(&mut self, size: usize) -> Result<Self::ChunksMut<'_>, Self::ChunksMutError> {
        Ok(self.0.chunks_mut(size))
    }
}

pub fn first_values(bytes: &mut Bytes) -> (Option<u8>, Option<u8>) {
    let read = bytes.index_subslice(..).iter_value().next();
    let write = bytes.index_subslice_mut(..).iter_value().next();
    (read, write)
}
