use malloc_size_of::{MallocConditionalSizeOf, MallocSizeOf, MallocSizeOfOps};
use malloc_size_of_derive::MallocSizeOf;

pub struct Shared;

impl MallocConditionalSizeOf for Shared {
    fn conditional_size_of(&self, _: &mut MallocSizeOfOps) -> usize {
        0
    }
}

#[derive(MallocSizeOf)]
pub struct Report<T> {
    pub values: [T; 2],
    #[ignore_malloc_size_of = "measured by the storage owner"]
    pub cached: Shared,
    #[conditional_malloc_size_of]
    pub shared: Shared,
}

pub fn size<T: MallocSizeOf>(report: &Report<T>, ops: &mut MallocSizeOfOps) -> usize {
    report.size_of(ops)
}
