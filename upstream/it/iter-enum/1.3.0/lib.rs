use iter_enum::{
    DoubleEndedIterator, ExactSizeIterator, Extend, FusedIterator, IndexedParallelIterator,
    Iterator, ParallelExtend, ParallelIterator,
};

#[derive(Iterator, DoubleEndedIterator, ExactSizeIterator, FusedIterator, Extend)]
pub enum Either<A, B> {
    First(A),
    Second(B),
}

#[derive(ParallelIterator, IndexedParallelIterator, ParallelExtend)]
pub enum Parallel<A, B> {
    First(A),
    Second(B),
}

pub fn total(iter: Either<std::ops::Range<u32>, std::vec::IntoIter<u32>>) -> u32 {
    iter.rev().sum()
}
