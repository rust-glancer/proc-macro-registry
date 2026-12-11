use spez::spez;

pub fn convert() -> u64 {
    spez! {
        for bound = 1u32;
        match u32 -> u64 { u64::from(bound) }
    }
}

pub fn debug_or_fallback() -> String {
    let value = 10u32;
    spez! {
        for value;
        match<T: std::fmt::Debug> T -> String { format!("{:?}", value) }
        match<T> T -> String { String::from("fallback") }
    }
}
