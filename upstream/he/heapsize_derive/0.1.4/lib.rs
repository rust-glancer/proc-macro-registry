extern crate heapsize;
#[macro_use]
extern crate heapsize_derive;

#[derive(HeapSizeOf)]
pub struct Buffer {
    pub contents: [String; 2],
    #[ignore_heap_size_of = "owned by the caller"]
    pub cache_key: String,
}
