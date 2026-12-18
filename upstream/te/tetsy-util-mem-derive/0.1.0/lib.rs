extern crate tetsy_util_mem;

#[macro_use]
extern crate tetsy_util_mem_derive;

#[derive(MallocSizeOf)]
pub struct Cache {
    pub data: [String; 2],
    #[ignore_malloc_size_of = "shared"]
    pub cached: String,
}

pub fn bytes(value: &Cache, ops: &mut tetsy_util_mem::MallocSizeOfOps) -> usize {
    use tetsy_util_mem::MallocSizeOf;
    value.size_of(ops)
}
