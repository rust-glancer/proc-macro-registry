use gen_nested_iter_yield::nested_iter_yield;

pub fn nested() -> impl Iterator<Item = Vec<u8>> {
    nested_iter_yield!(0u8..2, 2).into_iter()
}
