use with_builtin_macros::with_eager_expansions;

with_eager_expansions! {
    #[inline]
    pub fn #{concat_idents!(lookup_, value)}(value: u32) -> u32 {
        value + 1
    }
}

pub fn use_generated(value: u32) -> u32 {
    lookup_value(value)
}
