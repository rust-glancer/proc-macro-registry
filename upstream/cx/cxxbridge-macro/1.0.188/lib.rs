#[cxx::bridge(namespace = "demo::sample")]
pub mod ffi {
    struct Stats {
        count: u32,
        total: i32,
    }

    unsafe extern "C++" {
        include!("demo.h");

        #[cxx_name = "nextValue"]
        fn next_value(value: u32) -> u32;
    }
}

pub fn bridge_signature(value: ffi::Stats) -> (u32, i32) {
    (ffi::next_value(value.count), value.total)
}

#[cxx::bridge(namespace = "demo::sample")]
mod fallible {
    unsafe extern "C++" {
        include!("demo.h");
        fn parse(value: u32) -> Result<u32>;
    }
}

pub fn parse(value: u32) -> Result<u32, cxx::Exception> {
    fallible::parse(value)
}

#[cxx::bridge(namespace = "demo::sample")]
pub mod storage {
    unsafe extern "C++" {
        include!("demo.h");

        type Store;
        fn open() -> Result<UniquePtr<Store>>;

        #[rust_name = "item_count"]
        fn size(self: &Store) -> usize;
        fn load(self: &Store, key: u32) -> Result<u64>;
        fn put(self: Pin<&mut Store>, key: u32, value: u64);
    }
}

pub fn read_store(store: &storage::Store) -> Result<(usize, u64), cxx::Exception> {
    Ok((store.item_count(), store.load(0)?))
}

pub fn write_store(store: std::pin::Pin<&mut storage::Store>) {
    store.put(0, 42);
}

pub fn open_store() -> Result<cxx::UniquePtr<storage::Store>, cxx::Exception> {
    storage::open()
}

#[cxx::bridge]
pub mod buffers {
    unsafe extern "C++" {
        type Buffer;
        fn size(&self) -> usize;
        fn reset(self: Pin<&mut Self>);
        fn label(UniquePtr: i32, name: &CxxString) -> u32;
        fn make(name: &CxxString) -> UniquePtr<CxxString>;
    }
}

pub fn inspect(buffer: std::pin::Pin<&mut buffers::Buffer>, name: &cxx::CxxString) -> usize {
    let size = buffer.size();
    buffer.reset();
    let output = buffers::make(name);
    size + output.len()
}

pub fn label(name: &cxx::CxxString) -> u32 {
    buffers::label(42, name)
}
