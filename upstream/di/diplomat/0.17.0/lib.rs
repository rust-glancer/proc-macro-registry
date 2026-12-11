#[diplomat::bridge]
pub mod ffi {
    #[diplomat::opaque]
    pub struct Wrapper(i32);

    impl Wrapper {
        pub fn value(&self) -> i32 {
            self.0
        }
    }
}

pub enum Other {
    Ready,
    Closed,
}

#[diplomat::enum_convert(Other)]
pub enum Status {
    Ready,
    Closed,
}

#[diplomat::transparent_convert]
pub struct Measure(u32);

pub fn as_measure(raw: &u32) -> &Measure {
    Measure::transparent_convert(raw)
}
