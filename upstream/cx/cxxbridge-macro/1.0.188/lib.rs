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
